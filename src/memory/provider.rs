//! Memory provider for persistent context

use super::{Error, MemoryTurn, SqliteStore};
use async_trait::async_trait;

/// Memory provider configuration
#[derive(Clone, Debug)]
pub struct MemoryProviderConfig {
    /// Max turns to remember
    pub max_turns: usize,

    /// Enable FTS search
    pub enable_fts: bool,
}

impl Default for MemoryProviderConfig {
    fn default() -> Self {
        MemoryProviderConfig {
            max_turns: 100,
            enable_fts: true,
        }
    }
}

/// Memory turn
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MemoryTurn {
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,

    /// User message
    pub user_message: String,

    /// Assistant response
    pub assistant_response: String,

    /// Session ID
    pub session_id: String,
}

/// Memory provider trait
#[async_trait]
pub trait MemoryProvider: Send + Sync {
    /// Store a conversation turn
    async fn store_turn(&mut self, user_message: &str, response: &str) -> Result<(), Error>;

    /// Get recent turns
    async fn get_recent_turns(&self, limit: usize) -> Result<Vec<MemoryTurn>, Error>;

    /// Search across memory
    async fn search(&self, query: &str) -> Result<Vec<MemoryTurn>, Error>;

    /// Get memory count
    async fn count(&self) -> Result<usize, Error>;

    /// Clear all memory
    async fn clear(&mut self) -> Result<(), Error>;

    /// Build system prompt with memory
    async fn build_system_prompt(&self) -> Result<String, Error>;
}

/// SQLite-based memory provider
pub struct SqliteMemoryProvider {
    store: SqliteStore,
    config: MemoryProviderConfig,
    session_id: String,
}

impl SqliteMemoryProvider {
    /// Create a new memory provider
    pub fn new(db_path: &str, config: MemoryProviderConfig) -> Result<Self, Error> {
        let store = SqliteStore::new(db_path)?;
        let session_id = uuid::Uuid::new_v4().to_string();

        Ok(SqliteMemoryProvider {
            store,
            config,
            session_id,
        })
    }

    /// Set a specific session ID
    pub fn with_session_id(mut self, session_id: String) -> Self {
        self.session_id = session_id;
        self
    }
}

#[async_trait]
impl MemoryProvider for SqliteMemoryProvider {
    async fn store_turn(&mut self, user_message: &str, response: &str) -> Result<(), Error> {
        let turn = MemoryTurn {
            timestamp: chrono::Utc::now(),
            user_message: user_message.to_string(),
            assistant_response: response.to_string(),
            session_id: self.session_id.clone(),
        };

        self.store.store_turn(&turn).await
    }

    async fn get_recent_turns(&self, limit: usize) -> Result<Vec<MemoryTurn>, Error> {
        self.store.get_recent_turns(limit).await
    }

    async fn search(&self, query: &str) -> Result<Vec<MemoryTurn>, Error> {
        if !self.config.enable_fts {
            return Ok(Vec::new());
        }

        self.store.search(query).await
    }

    async fn count(&self) -> Result<usize, Error> {
        self.store.count().await
    }

    async fn clear(&mut self) -> Result<(), Error> {
        self.store.clear().await
    }

    async fn build_system_prompt(&self) -> Result<String, Error> {
        let turns = self.get_recent_turns(self.config.max_turns).await?;

        if turns.is_empty() {
            return Ok(String::new());
        }

        let mut prompt = String::from("## Recent Conversation Context\n\n");

        for turn in turns.iter().take(10) {
            prompt.push_str(&format!("User: {}\n", turn.user_message));
            prompt.push_str(&format!("Assistant: {}\n\n", turn.assistant_response));
        }

        Ok(prompt)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_memory_provider() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let config = MemoryProviderConfig::default();

        let mut provider = SqliteMemoryProvider::new(temp.path().to_str().unwrap(), config).unwrap();

        // Store a turn
        provider
            .store_turn("Hello", "Hi there!")
            .await
            .unwrap();

        // Retrieve it
        let turns = provider.get_recent_turns(10).await.unwrap();
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user_message, "Hello");
        assert_eq!(turns[0].assistant_response, "Hi there!");
    }

    #[tokio::test]
    async fn test_clear_memory() {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let config = MemoryProviderConfig::default();

        let mut provider = SqliteMemoryProvider::new(temp.path().to_str().unwrap(), config).unwrap();

        provider
            .store_turn("Hello", "Hi there!")
            .await
            .unwrap();

        provider.clear().await.unwrap();

        let turns = provider.get_recent_turns(10).await.unwrap();
        assert!(turns.is_empty());
    }
}
