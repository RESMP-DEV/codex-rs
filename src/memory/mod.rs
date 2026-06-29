//! Memory provider and skills system

pub mod provider;
pub mod skills;
pub mod store;

pub use provider::{MemoryProvider, MemoryProviderConfig};
pub use skills::{Skill, SkillStore};
pub use store::SqliteStore;

/// Memory configuration
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct Config {
    /// Enable memory persistence
    #[serde(default = "default_enabled")]
    pub enabled: bool,

    /// Database path
    #[serde(default = "default_db_path")]
    pub db_path: String,

    /// Skills directory
    #[serde(default = "default_skills_dir")]
    pub skills_dir: String,
}

fn default_enabled() -> bool {
    true
}

fn default_db_path() -> String {
    dirs_next::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-rs")
        .join("memory.db")
        .to_string_lossy()
        .to_string()
}

fn default_skills_dir() -> String {
    dirs_next::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("codex-rs")
        .join("skills")
        .to_string_lossy()
        .to_string()
}

impl Default for Config {
    fn default() -> Self {
        Config {
            enabled: default_enabled(),
            db_path: default_db_path(),
            skills_dir: default_skills_dir(),
        }
    }
}

use std::path::PathBuf;

/// Memory error types
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// Database error
    #[error("Database error: {0}")]
    Db(String),

    /// Serialization error
    #[error("Serialization error: {0}")]
    Serialization(String),

    /// Skill error
    #[error("Skill error: {0}")]
    Skill(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(String),
}

impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e.to_string())
    }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Serialization(e.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}
