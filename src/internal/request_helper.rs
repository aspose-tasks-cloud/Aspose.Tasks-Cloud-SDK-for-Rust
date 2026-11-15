/*
* MIT License

* Copyright (c) 2026 Aspose Pty Ltd

* Permission is hereby granted, free of charge, to any person obtaining a copy
* of this software and associated documentation files (the "Software"), to deal
* in the Software without restriction, including without limitation the rights
* to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
* copies of the Software, and to permit persons to whom the Software is
* furnished to do so, subject to the following conditions:

* The above copyright notice and this permission notice shall be included in all
* copies or substantial portions of the Software.

* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
* IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
* FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
* AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
* LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
* OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
* SOFTWARE.
*/

use serde::de::DeserializeOwned;

use crate::internal::auth::OAuth;
use crate::internal::configuration::Configuration;
use crate::internal::error::{ApiError, Error};

const CLIENT_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Shared state of the api client: configuration, HTTP client and token cache.
pub struct ApiContext {
    pub configuration: Configuration,
    pub client: reqwest::Client,
    pub auth: OAuth,
}

impl ApiContext {
    pub fn new(configuration: Configuration) -> ApiContext {
        // Connection reuse is disabled: some deployments of the service hang
        // when a second request arrives over a kept-alive connection (the other
        // Aspose.Tasks Cloud SDKs open a new connection per request as well).
        let timeout = configuration
            .timeout
            .unwrap_or(std::time::Duration::from_secs(600));
        let client = reqwest::Client::builder()
            .connect_timeout(std::time::Duration::from_secs(30))
            .timeout(timeout)
            .pool_max_idle_per_host(0)
            .build()
            .expect("failed to build the http client");

        ApiContext {
            configuration,
            client,
            auth: OAuth::new(),
        }
    }
}

/// Parameters of a single api call.
pub struct ApiRequest {
    pub method: reqwest::Method,
    /// Path relative to the api base url, e.g. `/tasks/{name}/tasks`.
    pub path: String,
    pub query: Vec<(String, String)>,
    pub headers: Vec<(String, String)>,
    pub body: Option<serde_json::Value>,
    /// Multipart file part: (part name, content).
    pub file: Option<(String, Vec<u8>)>,
}

impl ApiRequest {
    pub fn new(method: reqwest::Method, path: String, query: Vec<(String, String)>) -> ApiRequest {
        ApiRequest {
            method,
            path,
            query,
            headers: Vec::new(),
            body: None,
            file: None,
        }
    }

    pub fn with_header(mut self, name: &str, value: Option<String>) -> ApiRequest {
        if let Some(value) = value {
            self.headers.push((name.to_string(), value));
        }
        self
    }

    pub fn with_body(mut self, body: serde_json::Value) -> ApiRequest {
        self.body = Some(body);
        self
    }

    pub fn with_file(mut self, part_name: &str, content: Vec<u8>) -> ApiRequest {
        self.file = Some((part_name.to_string(), content));
        self
    }
}

pub fn http_method(name: &str) -> reqwest::Method {
    name.to_uppercase().parse().unwrap_or(reqwest::Method::GET)
}

/// Adds a parameter to the query or substitutes it into the url path.
///
/// Mirrors the behavior of the other Aspose.Tasks Cloud SDKs: when the path
/// contains a `{parameterName}` placeholder, the value replaces it; a `None`
/// value removes the `/{parameterName}` path segment altogether.
pub fn add_query_param(
    path: &mut String,
    query: &mut Vec<(String, String)>,
    name: &str,
    value: Option<String>,
) {
    match value {
        Some(value) => {
            let placeholder = format!("{{{}}}", name);
            if path.contains(&placeholder) {
                *path = path.replace(&placeholder, &value);
            } else {
                query.push((name.to_string(), value));
            }
        }
        None => {
            let segment = format!("/{{{}}}", name);
            *path = path.replace(&segment, "");
        }
    }
}

/// Invokes an api method and deserializes the JSON response.
pub async fn invoke_json<T: DeserializeOwned>(
    ctx: &ApiContext,
    request: ApiRequest,
) -> Result<T, Error> {
    let body = invoke(ctx, &request).await?;
    let mut value: serde_json::Value =
        serde_json::from_slice(&body).map_err(Error::Serialization)?;
    normalize_json_keys(&mut value);
    serde_json::from_value(value).map_err(Error::Serialization)
}

/// Renames response object keys to the canonical spec casing.
///
/// Depending on the serializer settings the service returns field names in
/// camelCase ("exists") or PascalCase ("Exists", "WBSDefinition"); the other
/// Aspose.Tasks Cloud SDKs match property names case-insensitively as well.
fn normalize_json_keys(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            for key in keys {
                let lower = key.to_lowercase();
                let canonical = crate::models::JSON_FIELD_NAMES
                    .binary_search_by(|(entry, _)| entry.cmp(&lower.as_str()))
                    .map(|index| crate::models::JSON_FIELD_NAMES[index].1);
                let mut inner = map.remove(&key).unwrap();
                normalize_json_keys(&mut inner);
                match canonical {
                    Ok(canonical) => map.insert(canonical.to_string(), inner),
                    Err(_) => map.insert(key, inner),
                };
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                normalize_json_keys(item);
            }
        }
        _ => {}
    }
}

/// Invokes an api method and returns the raw response bytes.
pub async fn invoke_binary(ctx: &ApiContext, request: ApiRequest) -> Result<Vec<u8>, Error> {
    invoke(ctx, &request).await
}

/// Invokes an api method and discards the response body.
pub async fn invoke_empty(ctx: &ApiContext, request: ApiRequest) -> Result<(), Error> {
    invoke(ctx, &request).await?;
    Ok(())
}

/// Invokes an api method, repeating the request once when the token expires.
async fn invoke(ctx: &ApiContext, request: &ApiRequest) -> Result<Vec<u8>, Error> {
    let token = ctx.auth.get_token(&ctx.client, &ctx.configuration).await?;
    let response = send(ctx, request, &token).await?;

    let response = if response.status() == reqwest::StatusCode::UNAUTHORIZED {
        let token = ctx
            .auth
            .refresh_token(&ctx.client, &ctx.configuration)
            .await?;
        send(ctx, request, &token).await?
    } else {
        response
    };

    let status = response.status();
    let body = response.bytes().await?.to_vec();

    if ctx.configuration.debug_mode {
        eprintln!(
            "RESPONSE {}: {}",
            status,
            String::from_utf8_lossy(&body[..body.len().min(10240)])
        );
    }

    if status.is_success() {
        return Ok(body);
    }

    Err(Error::Api(parse_api_error(status, &body)))
}

async fn send(
    ctx: &ApiContext,
    request: &ApiRequest,
    token: &str,
) -> Result<reqwest::Response, Error> {
    let url = format!("{}{}", ctx.configuration.get_api_base_url(), request.path);

    if ctx.configuration.debug_mode {
        eprintln!(
            "REQUEST {} {} query: {:?}",
            request.method, url, request.query
        );
        if let Some(body) = &request.body {
            eprintln!("REQUEST BODY: {}", body);
        }
    }

    let mut builder = ctx
        .client
        .request(request.method.clone(), url)
        .header("Authorization", format!("Bearer {}", token))
        .header("User-Agent", "tasks rust sdk")
        .header("x-aspose-client", "rust sdk")
        .header("x-aspose-client-version", CLIENT_VERSION)
        .header("Accept", "application/json");

    if !request.query.is_empty() {
        builder = builder.query(&request.query);
    }

    for (name, value) in &request.headers {
        builder = builder.header(name, value);
    }

    if let Some(body) = &request.body {
        builder = builder.json(body);
    }

    if let Some((part_name, content)) = &request.file {
        let part = reqwest::multipart::Part::bytes(content.clone()).file_name("file");
        let form = reqwest::multipart::Form::new().part(part_name.clone(), part);
        builder = builder.multipart(form);
    }

    builder.send().await.map_err(Error::Http)
}

/// Extracts an error message from an error response body.
fn parse_api_error(status: reqwest::StatusCode, body: &[u8]) -> ApiError {
    let body_text = String::from_utf8_lossy(body).to_string();
    let mut message = None;

    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(body) {
        let error = value.get("error").unwrap_or(&value);
        for key in ["message", "Message", "status", "Status"] {
            if let Some(text) = error.get(key).and_then(|v| v.as_str()) {
                message = Some(text.to_string());
                break;
            }
        }
    }

    ApiError {
        code: status.as_u16(),
        message: message.unwrap_or_else(|| {
            status
                .canonical_reason()
                .unwrap_or("unknown error")
                .to_string()
        }),
        body: body_text,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn normalize_json_keys_renames_fields_to_the_spec_casing() {
        let mut value = serde_json::json!({
            "Code": 200,
            "Status": "OK",
            "WBSDefinition": {"GenerateWBSCode": true, "codePrefix": "MSP"},
            "Unknown": [{"Exists": false}]
        });

        super::normalize_json_keys(&mut value);

        assert_eq!(
            value,
            serde_json::json!({
                "code": 200,
                "status": "OK",
                "wbsDefinition": {"generateWBSCode": true, "codePrefix": "MSP"},
                "Unknown": [{"exists": false}]
            })
        );
    }
}
