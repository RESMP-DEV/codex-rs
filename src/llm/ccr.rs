//! CCR-Rust client implementation

use super::{Error, StreamChunk};
use hyper::{Method, Request};
use hyper_util::{
    client::legacy::{Client, connect::HttpConnector},
    rt::TokioExecutor,
};
use hyper::body::Bytes;
use hyper::StatusCode;
use serde_json::Value;
use std::time::Duration;
use tokio::time::timeout;

/// CCR-Rust HTTP client
pub struct CcrClient {
    client: Client<HttpConnector, Full<Bytes>>,
    endpoint: String,
    timeout: Duration,
}

impl CcrClient {
    /// Create a new CCR client
    pub fn new(endpoint: String) -> Self {
        let client = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(Duration::from_secs(90))
            .build_http();

        CcrClient {
            client,
            endpoint,
            timeout: Duration::from_secs(120),
        }
    }

    /// Set request timeout
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Build a URL for the given path
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.endpoint, path)
    }

    /// Send a POST request
    pub async fn post(&self, path: &str, body: &Value) -> Result<Value, Error> {
        let url = self.url(path);
        let body_bytes = serde_json::to_vec(body)
            .map_err(|e| Error::Http(format!("Failed to serialize: {}", e)))?;

        let req = Request::builder()
            .method(Method::POST)
            .uri(url)
            .header("content-type", "application/json")
            .body(Full::new(Bytes::from(body_bytes)))
            .map_err(|e| Error::Http(format!("Failed to build request: {}", e)))?;

        let response = timeout(self.timeout, self.client.request(req))
            .await
            .map_err(|_| Error::Http("Request timed out".to_string()))?
            .map_err(|e| Error::Http(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            return Err(Error::Api(format!("Request failed with status: {}", status)));
        }

        let body_bytes = hyper::body::to_bytes(response.into_body())
            .await
            .map_err(|e| Error::Http(format!("Failed to read body: {}", e)))?;

        serde_json::from_slice(&body_bytes)
            .map_err(|e| Error::Parse(format!("Failed to parse response: {}", e)))
    }

    /// Send a streaming POST request
    pub async fn stream(&self, path: &str, body: &Value) -> Result<ResponseStream, Error> {
        let url = self.url(path);
        let body_bytes = serde_json::to_vec(body)
            .map_err(|e| Error::Http(format!("Failed to serialize: {}", e)))?;

        let req = Request::builder()
            .method(Method::POST)
            .uri(url)
            .header("content-type", "application/json")
            .body(Full::new(Bytes::from(body_bytes)))
            .map_err(|e| Error::Http(format!("Failed to build request: {}", e)))?;

        let response = timeout(self.timeout, self.client.request(req))
            .await
            .map_err(|_| Error::Http("Request timed out".to_string()))?
            .map_err(|e| Error::Http(format!("Request failed: {}", e)))?;

        if !response.status().is_success() {
            let status = response.status();
            return Err(Error::Api(format!("Request failed with status: {}", status)));
        }

        Ok(ResponseStream::new(response.into_body()))
    }
}

/// Streaming response
pub struct ResponseStream {
    body: hyper::body::Incoming,
}

impl ResponseStream {
    fn new(body: hyper::body::Incoming) -> Self {
        ResponseStream { body }
    }

    /// Get the next chunk from the stream
    pub async fn next(&mut self) -> Option<StreamChunk> {
        use http_body_util::BodyExt;
        use futures_util::StreamExt;

        match futures_util::StreamExt::next(&mut self.body).await {
            Some(Ok(frame)) => {
                if let Some(data) = frame.data() {
                    let text = String::from_utf8_lossy(data);
                    // Parse SSE format: "data: {...}"
                    for line in text.lines() {
                        if let Some(content) = line.strip_prefix("data: ") {
                            if content == "[DONE]" {
                                return Some(StreamChunk::Done);
                            }
                            if let Ok(json) = serde_json::from_str::<Value>(content) {
                                if let Some(delta) = json["choices"][0]["delta"]["content"].as_str() {
                                    return Some(StreamChunk::Content(delta.to_string()));
                                }
                            }
                        }
                    }
                }
                // Continue polling for more data
                self.next().await
            }
            Some(Err(e)) => Some(StreamChunk::Error(e.to_string())),
            None => Some(StreamChunk::Done),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_url_building() {
        let client = CcrClient::new("http://localhost:3456".to_string());
        assert_eq!(client.url("/v1/chat"), "http://localhost:3456/v1/chat");
    }

    #[test]
    fn test_with_timeout() {
        let client = CcrClient::new("http://localhost:3456".to_string())
            .with_timeout(Duration::from_secs(60));

        assert_eq!(client.timeout, Duration::from_secs(60));
    }
}

// Re-export Full for use in this module
use http_body_util::Full;
