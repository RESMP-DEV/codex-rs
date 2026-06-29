//! LLM client module with CCR-Rust integration

pub mod client;
pub mod ccr;

pub use client::{ChatResponse, LlmClient, Message, Usage};
pub use ccr::CcrClient;

/// LLM configuration
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct Config {
    /// CCR-Rust endpoint URL
    #[serde(default = "default_endpoint")]
    pub endpoint: String,

    /// Default model to use
    #[serde(default)]
    pub model: Option<String>,

    /// API key (if not using CCR-Rust)
    #[serde(default)]
    pub api_key: Option<String>,

    /// Request timeout in seconds
    #[serde(default = "default_timeout")]
    pub timeout: u64,

    /// Enable streaming
    #[serde(default = "default_streaming")]
    pub streaming: bool,
}

fn default_endpoint() -> String {
    "http://127.0.0.1:3456".to_string()
}

fn default_timeout() -> u64 {
    120
}

fn default_streaming() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config {
            endpoint: default_endpoint(),
            model: None,
            api_key: None,
            timeout: default_timeout(),
            streaming: default_streaming(),
        }
    }
}

/// LLM error types
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// HTTP request error
    #[error("HTTP error: {0}")]
    Http(String),

    /// Response parsing error
    #[error("Parse error: {0}")]
    Parse(String),

    /// Rate limit error
    #[error("Rate limited: {0}")]
    RateLimited(String),

    /// API error from provider
    #[error("API error: {0}")]
    Api(String),
}

/// Stream chunk
#[derive(Debug, Clone)]
pub enum StreamChunk {
    /// Content delta
    Content(String),

    /// Done signal
    Done,

    /// Error
    Error(String),
}

/// Chat message
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Message {
    /// Role: system, user, assistant, or tool
    pub role: String,

    /// Message content
    pub content: String,
}

/// Chat response
#[derive(Debug, Clone)]
pub struct ChatResponse {
    /// Response content
    pub content: String,

    /// Token usage (if available)
    pub usage: Option<Usage>,

    /// Model used
    pub model: String,
}

/// Token usage information
#[derive(Debug, Clone)]
pub struct Usage {
    /// Input tokens
    pub prompt_tokens: u32,

    /// Output tokens
    pub completion_tokens: u32,

    /// Total tokens
    pub total_tokens: u32,
}
