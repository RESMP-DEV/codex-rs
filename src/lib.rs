//! Codex-RS: A Rust-based coding agent
//!
//! This library combines features from Aider (code understanding), Hermes Agent (memory/skills),
//! and CCR-Rust (LLM routing) to create a fast, reliable coding agent.

#![warn(missing_docs)]
#![warn(unused_extern_crates)]

pub mod agent;
pub mod cli;
pub mod code;
pub mod llm;
pub mod memory;

// Re-export commonly used types
pub use memory::MemoryTurn;

#[cfg(feature = "tui")]
pub mod tui;

pub use agent::Agent;
pub use cli::Cli;
pub use llm::client::LlmClient;

/// Result type for Codex-RS operations
pub type Result<T> = std::result::Result<T, Error>;

/// Error types for Codex-RS
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// LLM client errors
    #[error("LLM error: {0}")]
    Llm(#[from] llm::Error),

    /// Code understanding errors
    #[error("Code error: {0}")]
    Code(#[from] code::Error),

    /// Memory provider errors
    #[error("Memory error: {0}")]
    Memory(#[from] memory::Error),

    /// Git operation errors
    #[error("Git error: {0}")]
    Git(#[from] git2::Error),

    /// IO errors
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Serialization errors
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    /// Generic error with message
    #[error("{0}")]
    Message(String),
}

/// Codex-RS configuration
#[derive(Clone, Debug, serde::Deserialize)]
pub struct Config {
    /// LLM backend configuration
    pub llm: llm::Config,

    /// Code understanding configuration
    pub code: code::Config,

    /// Memory provider configuration
    pub memory: memory::Config,

    /// Agent configuration
    pub agent: agent::Config,
}

impl Config {
    /// Load configuration from a file
    pub fn from_file(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)
            .map_err(|e| Error::Message(format!("Failed to parse config: {}", e)))?;
        Ok(config)
    }

    /// Load configuration from default location
    pub fn load_default() -> Result<Self> {
        let config_dir = directories::ProjectDirs::from("com.resmp", "AlphaHENG", "codex-rs")
            .ok_or_else(|| Error::Message("Failed to determine config directory".into()))?;

        let config_path = config_dir.config_dir().join("config.toml");
        if config_path.exists() {
            Self::from_file(config_path)
        } else {
            // Return default config
            Ok(Config::default())
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            llm: llm::Config::default(),
            code: code::Config::default(),
            memory: memory::Config::default(),
            agent: agent::Config::default(),
        }
    }
}
