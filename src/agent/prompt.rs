//! Prompt building

use super::Error;
use crate::code::{RepoMap, RepoMapConfig};
use crate::memory::MemoryProvider;
use std::path::PathBuf;

/// Prompt builder
pub struct PromptBuilder {
    config: super::Config,
    work_dir: PathBuf,
    repo_map: Option<RepoMap>,
    system_prompt: String,
}

impl PromptBuilder {
    /// Create a new prompt builder
    pub fn new(config: super::Config) -> Self {
        let work_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        PromptBuilder {
            config,
            work_dir,
            repo_map: None,
            system_prompt: default_system_prompt(),
        }
    }

    /// Set the working directory
    pub fn with_work_dir(mut self, dir: PathBuf) -> Self {
        self.work_dir = dir;
        self
    }

    /// Enable repo map
    pub fn with_repo_map(mut self, config: RepoMapConfig) -> Result<Self, Error> {
        let repo_map = RepoMap::new(self.work_dir.clone(), config)
            .map_err(|e| Error::Prompt(format!("Failed to create repo map: {}", e)))?;
        self.repo_map = Some(repo_map);
        Ok(self)
    }

    /// Set a custom system prompt
    pub fn with_system_prompt(mut self, prompt: String) -> Self {
        self.system_prompt = prompt;
        self
    }

    /// Build a prompt for the user message
    pub async fn build(&self, user_message: &str) -> Result<String, Error> {
        let mut prompt = self.system_prompt.clone();

        // Add repo map context if available
        if let Some(repo_map) = &self.repo_map {
            if let Ok(Some(context)) = repo_map.get_context() {
                prompt.push_str("\n\n## Codebase Context\n\n");
                prompt.push_str(&context);
            }
        }

        // Add user message
        prompt.push_str("\n\n## User Message\n\n");
        prompt.push_str(user_message);

        Ok(prompt)
    }
}

impl Default for PromptBuilder {
    fn default() -> Self {
        Self::new(super::Config::default())
    }
}

/// Default system prompt
fn default_system_prompt() -> String {
    r#"You are Codex-RS, a coding assistant built with Rust.

Your purpose is to help users write, understand, and debug code. You have access to tools that allow you to read and write files, run commands, and interact with git repositories.

When responding:
- Be concise and direct
- Show code when relevant
- Explain your reasoning for complex changes
- Use tools to verify your changes when possible

You are designed to work efficiently in large codebases and can handle multi-file changes.
"#.to_string()
}
