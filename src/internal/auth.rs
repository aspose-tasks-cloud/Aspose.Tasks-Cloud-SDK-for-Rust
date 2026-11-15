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

//! OAuth authentication logic for api calls.

use serde::Deserialize;
use tokio::sync::Mutex;

use crate::internal::configuration::Configuration;
use crate::internal::error::Error;

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

/// Implements OAuth (client credentials flow) authentication with token caching.
pub struct OAuth {
    access_token: Mutex<Option<String>>,
}

impl OAuth {
    pub fn new() -> OAuth {
        OAuth {
            access_token: Mutex::new(None),
        }
    }

    /// Returns the cached access token. If the token is not available, requests a new one.
    pub async fn get_token(
        &self,
        client: &reqwest::Client,
        configuration: &Configuration,
    ) -> Result<String, Error> {
        let mut guard = self.access_token.lock().await;
        if let Some(token) = guard.as_ref() {
            return Ok(token.clone());
        }

        let token = request_token(client, configuration).await?;
        *guard = Some(token.clone());
        Ok(token)
    }

    /// Handles a 401 response by requesting a new token.
    pub async fn refresh_token(
        &self,
        client: &reqwest::Client,
        configuration: &Configuration,
    ) -> Result<String, Error> {
        let mut guard = self.access_token.lock().await;
        let token = request_token(client, configuration).await?;
        *guard = Some(token.clone());
        Ok(token)
    }
}

async fn request_token(
    client: &reqwest::Client,
    configuration: &Configuration,
) -> Result<String, Error> {
    let params = [
        ("grant_type", "client_credentials"),
        ("client_id", configuration.app_sid.as_str()),
        ("client_secret", configuration.app_key.as_str()),
    ];

    let response = client
        .post(configuration.get_auth_url())
        .form(&params)
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
        return Err(Error::Auth(format!(
            "auth server returned {}: {}",
            status.as_u16(),
            body
        )));
    }

    match serde_json::from_str::<TokenResponse>(&body) {
        Ok(token_response) => Ok(token_response.access_token),
        Err(_) => Err(Error::Auth(
            "Failed to obtain access token from auth server.".to_string(),
        )),
    }
}
