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

/// An error returned by the Aspose.Tasks Cloud API with a non-success status code.
#[derive(Debug)]
pub struct ApiError {
    /// HTTP status code.
    pub code: u16,
    /// Error message extracted from the response body (or the HTTP status text).
    pub message: String,
    /// Raw response body.
    pub body: String,
}

/// Error type of all SDK operations.
#[derive(Debug)]
pub enum Error {
    /// The API returned a non-success status code.
    Api(ApiError),
    /// Transport-level error (connection, TLS, timeout etc.).
    Http(reqwest::Error),
    /// Failed to serialize a request or deserialize a response.
    Serialization(serde_json::Error),
    /// Failed to obtain an access token.
    Auth(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Api(e) => write!(f, "api error {}: {}", e.code, e.message),
            Error::Http(e) => write!(f, "http error: {}", e),
            Error::Serialization(e) => write!(f, "serialization error: {}", e),
            Error::Auth(message) => write!(f, "authentication error: {}", message),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Http(e) => Some(e),
            Error::Serialization(e) => Some(e),
            _ => None,
        }
    }
}

impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Error {
        Error::Http(e)
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Error {
        Error::Serialization(e)
    }
}
