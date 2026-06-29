//! LLM client with CCR-Rust integration

use super::{ccr::CcrClient, Config, Error, Message, StreamChunk, Usage, ChatResponse};
use std::time::Duration;

/// LLM client
pub struct LlmClient {
    ccr_client: CcrClient,
    config: Config,
}

impl LlmClient {
    /// Create a new LLM client
    pub fn new(config: Config) -> Self {
        let ccr_client = CcrClient::new(config.endpoint.clone());

        LlmClient {
            ccr_client,
            config,
        }
    }

    /// Send a chat request
    pub async fn chat(&self, prompt: &str) -> Result<String, Error> {
        let messages = vec![Message {
            role: "user".to_string(),
            content: prompt.to_string(),
        }];

        let response = self.chat_messages(&messages).await?;
        Ok(response.content)
    }

    /// Send a chat request with full messages array
    pub async fn chat_messages(&self, messages: &[Message]) -> Result<ChatResponse, Error> {
        let model = self.config.model.clone().unwrap_or_else(|| "default".to_string());

        let request = serde_json::json!({
            "model": model,
            "messages": messages,
        });

        let response = self
            .ccr_client
            .post("/v1/chat/completions", &request)
            .await?;

        self.parse_chat_response(&response)
    }

    /// Stream a chat response
    pub async fn stream_chat(&self, prompt: &str) -> Result<String, Error> {
        let messages = vec![Message {
            role: "user".to_string(),
            content: prompt.to_string(),
        }];

        let model = self.config.model.clone().unwrap_or_else(|| "default".to_string());

        let request = serde_json::json!({
            "model": model,
            "messages": messages,
            "stream": true,
        });

        let mut stream = self.ccr_client.stream("/v1/chat/completions", &request).await?;

        let mut full_response = String::new();

        while let Some(chunk) = stream.next().await {
            match chunk {
                StreamChunk::Content(delta) => {
                    full_response.push_str(&delta);
                }
                StreamChunk::Done => break,
                StreamChunk::Error(e) => return Err(Error::Http(e)),
            }
        }

        Ok(full_response)
    }

    /// Parse a chat response from JSON
    fn parse_chat_response(&self, json: &serde_json::Value) -> Result<ChatResponse, Error> {
        let choices = json["choices"]
            .as_array()
            .ok_or_else(|| Error::Parse("Missing choices".to_string()))?;

        let first = choices
            .first()
            .ok_or_else(|| Error::Parse("Empty choices".to_string()))?;

        let message = &first["message"];
        let content = message["content"]
            .as_str()
            .ok_or_else(|| Error::Parse("Missing content".to_string()))?
            .to_string();

        let usage = json["usage"].as_object().map(|u| Usage {
            prompt_tokens: u["prompt_tokens"].as_u64().unwrap_or(0) as u32,
            completion_tokens: u["completion_tokens"].as_u64().unwrap_or(0) as u32,
            total_tokens: u["total_tokens"].as_u64().unwrap_or(0) as u32,
        });

        let model = json["model"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();

        Ok(ChatResponse {
            content,
            usage,
            model,
        })
    }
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

impl From<Config> for LlmClient {
    fn from(config: Config) -> Self {
        Self::new(config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_chat_response() {
        let json = serde_json::json!({
            "choices": [{
                "message": {
                    "content": "Hello, world!"
                }
            }],
            "model": "test-model",
            "usage": {
                "prompt_tokens": 10,
                "completion_tokens": 5,
                "total_tokens": 15
            }
        });

        let client = LlmClient::new(Config::default());
        let response = client.parse_chat_response(&json).unwrap();

        assert_eq!(response.content, "Hello, world!");
        assert_eq!(response.model, "test-model");
        assert!(response.usage.is_some());
        let usage = response.usage.unwrap();
        assert_eq!(usage.prompt_tokens, 10);
        assert_eq!(usage.completion_tokens, 5);
        assert_eq!(usage.total_tokens, 15);
    }
}
