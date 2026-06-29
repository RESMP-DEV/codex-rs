//! Code understanding module

pub mod git;
pub mod languages;
pub mod repomap;

pub use git::GitRepo;
pub use repomap::{RepoMap, RepoMapConfig};

/// Code configuration
#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
pub struct Config {
    /// Maximum tokens for repo map
    #[serde(default = "default_max_map_tokens")]
    pub max_map_tokens: usize,

    /// Enable git integration
    #[serde(default = "default_git_enabled")]
    pub git_enabled: bool,

    /// Paths to ignore
    #[serde(default)]
    pub ignore_paths: Vec<String>,
}

fn default_max_map_tokens() -> usize {
    1024
}

fn default_git_enabled() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Config {
            max_map_tokens: default_max_map_tokens(),
            git_enabled: default_git_enabled(),
            ignore_paths: Vec::new(),
        }
    }
}

/// Code error types
#[derive(thiserror::Error, Debug)]
pub enum Error {
    /// Git error
    #[error("Git error: {0}")]
    Git(String),

    /// Parse error
    #[error("Parse error: {0}")]
    Parse(String),

    /// File IO error
    #[error("IO error: {0}")]
    Io(String),
}

impl From<git2::Error> for Error {
    fn from(e: git2::Error) -> Self {
        Error::Git(e.to_string())
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e.to_string())
    }
}
