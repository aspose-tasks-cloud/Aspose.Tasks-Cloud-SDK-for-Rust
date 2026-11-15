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

const DEFAULT_BASE_URL: &str = "https://api.aspose.cloud";

/// Tasks API configuration.
#[derive(Debug, Clone)]
pub struct Configuration {
    /// App SID (client id).
    pub app_sid: String,
    /// App key (client secret).
    pub app_key: String,
    /// Base Url.
    pub base_url: String,
    /// Auth Url. When `None`, `{base_url}/connect/token` is used.
    pub auth_url: Option<String>,
    /// A value indicating whether debug mode is enabled.
    /// In debug mode all requests and responses are logged to stderr.
    pub debug_mode: bool,
    /// Total timeout of a single api call. `None` means the default (10 minutes).
    pub timeout: Option<std::time::Duration>,
}

impl Configuration {
    /// Creates a new configuration with the default base url.
    pub fn new(app_sid: impl Into<String>, app_key: impl Into<String>) -> Configuration {
        Configuration {
            app_sid: app_sid.into(),
            app_key: app_key.into(),
            base_url: DEFAULT_BASE_URL.to_string(),
            auth_url: None,
            debug_mode: false,
            timeout: None,
        }
    }

    /// Sets a custom base url.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Configuration {
        self.base_url = base_url.into();
        self
    }

    /// Sets a custom auth url.
    pub fn with_auth_url(mut self, auth_url: impl Into<String>) -> Configuration {
        self.auth_url = Some(auth_url.into());
        self
    }

    /// Enables or disables debug mode.
    pub fn with_debug_mode(mut self, debug_mode: bool) -> Configuration {
        self.debug_mode = debug_mode;
        self
    }

    /// Sets the total timeout of a single api call.
    pub fn with_timeout(mut self, timeout: std::time::Duration) -> Configuration {
        self.timeout = Some(timeout);
        self
    }

    /// Returns the api base url.
    pub(crate) fn get_api_base_url(&self) -> String {
        format!("{}/v3.0", self.base_url.trim_end_matches('/'))
    }

    /// Returns the token endpoint url.
    pub(crate) fn get_auth_url(&self) -> String {
        match &self.auth_url {
            Some(auth_url) => auth_url.clone(),
            None => format!("{}/connect/token", self.base_url.trim_end_matches('/')),
        }
    }
}
