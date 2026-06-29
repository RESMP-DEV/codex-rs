//! Code repository map using tree-sitter
//!
//! Provides AST-based code understanding for context building.

use super::Error;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[cfg(test)]
use tempfile;

/// Repository map configuration
#[derive(Clone, Debug)]
pub struct RepoMapConfig {
    /// Maximum tokens for the map
    pub max_tokens: usize,

    /// Files to exclude
    pub exclude: Vec<String>,

    /// Enable caching
    pub cache: bool,
}

impl Default for RepoMapConfig {
    fn default() -> Self {
        RepoMapConfig {
            max_tokens: 1024,
            exclude: vec![
                ".git".into(),
                "node_modules".into(),
                "target".into(),
                "__pycache__".into(),
                ".venv".into(),
            ],
            cache: true,
        }
    }
}

/// Code tag extracted from AST
#[derive(Debug, Clone)]
pub struct Tag {
    /// File path relative to repo root
    pub file: String,

    /// Line number
    pub line: usize,

    /// Symbol name
    pub name: String,

    /// Symbol kind (function, class, etc.)
    pub kind: String,
}

/// Repository map for code understanding
pub struct RepoMap {
    root: PathBuf,
    config: RepoMapConfig,
    tags: HashMap<String, Vec<Tag>>,
}

impl RepoMap {
    /// Create a new repo map
    pub fn new(root: PathBuf, config: RepoMapConfig) -> Result<Self, Error> {
        let mut repo_map = RepoMap {
            root,
            config,
            tags: HashMap::new(),
        };

        repo_map.build()?;

        Ok(repo_map)
    }

    /// Build the repo map by scanning files
    fn build(&mut self) -> Result<(), Error> {
        // Placeholder for tree-sitter based parsing
        // In a full implementation, this would:
        // 1. Walk the directory tree
        // 2. Parse each source file with appropriate tree-sitter parser
        // 3. Extract symbols (functions, classes, etc.)
        // 4. Cache results

        Ok(())
    }

    /// Get context for LLM prompt
    pub fn get_context(&self) -> Result<Option<String>, Error> {
        if self.tags.is_empty() {
            return Ok(None);
        }

        let mut context = String::new();
        let mut total_tokens = 0;

        for (file, tags) in self.tags.iter() {
            let file_context = self.format_file_tags(file, tags);
            let estimated_tokens = file_context.len() / 4; // Rough estimate

            if total_tokens + estimated_tokens > self.config.max_tokens {
                break;
            }

            context.push_str(&file_context);
            context.push('\n');
            total_tokens += estimated_tokens;
        }

        Ok(Some(context))
    }

    /// Format tags for a single file
    fn format_file_tags(&self, file: &str, tags: &[Tag]) -> String {
        let mut result = format!("{}\n", file);

        for tag in tags {
            result.push_str(&format!("  {}: {} @ {}\n", tag.kind, tag.name, tag.line));
        }

        result
    }

    /// Get tags for a specific file
    pub fn get_file_tags(&self, file: &str) -> Option<&[Tag]> {
        self.tags.get(file).map(|v| v.as_slice())
    }

    /// Search for symbols by name
    pub fn search(&self, query: &str) -> Vec<&Tag> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();

        for tags in self.tags.values() {
            for tag in tags {
                if tag.name.to_lowercase().contains(&query_lower) {
                    results.push(tag);
                }
            }
        }

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_repo_map_creation() {
        let temp = tempfile::TempDir::unwrap();
        let config = RepoMapConfig::default();

        let repo_map = RepoMap::new(temp.path().to_path_buf(), config);

        assert!(repo_map.is_ok());
    }

    #[test]
    fn test_get_context_empty() {
        let temp = tempfile::TempDir::unwrap();
        let config = RepoMapConfig::default();

        let repo_map = RepoMap::new(temp.path().to_path_buf(), config).unwrap();
        let context = repo_map.get_context().await.unwrap();

        assert!(context.is_none());
    }
}
