//! Agent core module
//!
//! Orchestrates all components into a cohesive agent.

pub mod core;
pub mod executor;
pub mod prompt;
pub mod tools;

pub use core::Agent;
pub use executor::TaskExecutor;
pub use prompt::PromptBuilder;
pub use tools::ToolRegistry;

/// Agent configuration
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct Config {
    /// Maximum number of tool iterations per turn
    #[serde(default = "default_max_iterations")]
    pub max_iterations: usize,

    /// Enable streaming responses
    #[serde(default = "default_streaming")]
    pub streaming: bool,

    /// Timeout for tool execution (seconds)
    #[serde(default = "default_tool_timeout")]
    pub tool_timeout: u64,
}

fn default_max_iterations() -> usize {
    10
}

fn default_streaming() -> bool {
    true
}

fn default_tool_timeout() -> u64 {
    30
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_iterations: default_max_iterations(),
            streaming: default_streaming(),
            tool_timeout: default_tool_timeout(),
        }
    }
}

/// Agent error types
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// Tool execution error
    #[error("Tool error: {0}")]
    Tool(String),

    /// Prompt building error
    #[error("Prompt error: {0}")]
    Prompt(String),

    /// Task execution error
    #[error("Task error: {0}")]
    Task(String),

    /// LLM client error
    #[error("LLM error: {0}")]
    Llm(String),

    /// Code error
    #[error("Code error: {0}")]
    Code(String),
}
