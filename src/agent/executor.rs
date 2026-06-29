//! Task execution

use super::{Error, ToolRegistry};
use crate::code::GitRepo;
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;
use tokio::process::Command;
use tokio::time::timeout;

/// Task executor
pub struct TaskExecutor {
    tool_registry: ToolRegistry,
    work_dir: PathBuf,
    tool_timeout: Duration,
    git: Option<GitRepo>,
}

impl TaskExecutor {
    /// Create a new task executor
    pub fn new(config: super::Config, tool_registry: ToolRegistry) -> Self {
        let work_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

        TaskExecutor {
            tool_registry,
            work_dir,
            tool_timeout: Duration::from_secs(config.tool_timeout),
            git: None,
        }
    }

    /// Set the working directory
    pub fn with_work_dir(mut self, dir: PathBuf) -> Self {
        self.work_dir = dir;
        self
    }

    /// Enable git integration
    pub fn with_git(mut self, git: GitRepo) -> Self {
        self.git = Some(git);
        self
    }

    /// Execute a tool by name
    pub async fn execute_tool(&self, name: &str, arguments: &Value) -> Result<String, Error> {
        match name {
            "read_file" => self.read_file(arguments).await,
            "write_file" => self.write_file(arguments).await,
            "run_command" => self.run_command(arguments).await,
            "git_status" => self.git_status().await,
            "git_diff" => self.git_diff(arguments).await,
            "git_commit" => self.git_commit(arguments).await,
            _ => self.custom_tool(name, arguments).await,
        }
    }

    /// Read a file
    async fn read_file(&self, args: &Value) -> Result<String, Error> {
        let path = args["path"]
            .as_str()
            .ok_or_else(|| Error::Task("Missing 'path' argument".to_string()))?;

        let full_path = self.work_dir.join(path);
        let content = tokio::fs::read_to_string(&full_path)
            .await
            .map_err(|e| Error::Task(format!("Failed to read file: {}", e)))?;

        Ok(content)
    }

    /// Write a file
    async fn write_file(&self, args: &Value) -> Result<String, Error> {
        let path = args["path"]
            .as_str()
            .ok_or_else(|| Error::Task("Missing 'path' argument".to_string()))?;

        let content = args["content"]
            .as_str()
            .ok_or_else(|| Error::Task("Missing 'content' argument".to_string()))?;

        let full_path = self.work_dir.join(path);

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| Error::Task(format!("Failed to create directory: {}", e)))?;
        }

        tokio::fs::write(&full_path, content)
            .await
            .map_err(|e| Error::Task(format!("Failed to write file: {}", e)))?;

        Ok(format!("Wrote {} bytes to {}", content.len(), path))
    }

    /// Run a shell command
    async fn run_command(&self, args: &Value) -> Result<String, Error> {
        let command = args["command"]
            .as_str()
            .ok_or_else(|| Error::Task("Missing 'command' argument".to_string()))?;

        let (shell, shell_arg) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };

        let output = timeout(
            self.tool_timeout,
            Command::new(shell)
                .arg(shell_arg)
                .arg(command)
                .current_dir(&self.work_dir)
                .output(),
        )
        .await
        .map_err(|_| Error::Task("Command timed out".to_string()))?
        .map_err(|e| Error::Task(format!("Failed to run command: {}", e)))?;

        if output.status.success() {
            let stdout = String::from_utf8_lossy(&output.stdout);
            Ok(stdout.to_string())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(Error::Task(format!("Command failed: {}", stderr)))
        }
    }

    /// Get git status
    async fn git_status(&self) -> Result<String, Error> {
        let git = self
            .git
            .as_ref()
            .ok_or_else(|| Error::Task("Git not initialized".to_string()))?;

        git.status().await.map_err(|e| Error::Task(e.to_string()))
    }

    /// Get git diff
    async fn git_diff(&self, args: &Value) -> Result<String, Error> {
        let git = self
            .git
            .as_ref()
            .ok_or_else(|| Error::Task("Git not initialized".to_string()))?;

        let path = args.get("path").and_then(|v| v.as_str());

        git.diff(path).await.map_err(|e| Error::Task(e.to_string()))
    }

    /// Commit changes
    async fn git_commit(&self, args: &Value) -> Result<String, Error> {
        let git = self
            .git
            .as_ref()
            .ok_or_else(|| Error::Task("Git not initialized".to_string()))?;

        let message = args["message"]
            .as_str()
            .ok_or_else(|| Error::Task("Missing 'message' argument".to_string()))?;

        git.commit(message).await.map_err(|e| Error::Task(e.to_string()))
    }

    /// Execute a custom tool from the registry
    async fn custom_tool(&self, name: &str, arguments: &Value) -> Result<String, Error> {
        self.tool_registry.execute(name, arguments).await
    }
}
