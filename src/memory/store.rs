//! SQLite store for memory persistence

use super::{Error, MemoryTurn};
use rusqlite::{params, Connection};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// SQLite store for memory
pub struct SqliteStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStore {
    /// Create a new SQLite store
    pub fn new(path: impl AsRef<Path>) -> Result<Self, Error> {
        let conn = Connection::open(path)?;

        // Create tables
        conn.execute(
            "CREATE TABLE IF NOT EXISTS memory_turns (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                user_message TEXT NOT NULL,
                assistant_response TEXT NOT NULL,
                session_id TEXT NOT NULL
            )",
            [],
        )?;

        // Create FTS table
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS memory_fts USING fts5(
                user_message,
                assistant_response,
                content=memory_turns,
                content_rowid=id
            )",
            [],
        )?;

        // Create triggers for FTS
        conn.execute(
            "CREATE TRIGGER IF NOT EXISTS memory_ai AFTER INSERT ON memory_turns BEGIN
                INSERT INTO memory_fts(rowid, user_message, assistant_response)
                VALUES (new.id, new.user_message, new.assistant_response);
            END",
            [],
        )?;

        conn.execute(
            "CREATE TRIGGER IF NOT EXISTS memory_ad AFTER DELETE ON memory_turns BEGIN
                INSERT INTO memory_fts(memory_fts, rowid, user_message, assistant_response)
                VALUES ('delete', old.id, old.user_message, old.assistant_response);
            END",
            [],
        )?;

        Ok(SqliteStore {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Store a turn
    pub async fn store_turn(&self, turn: &MemoryTurn) -> Result<(), Error> {
        let conn = self.conn.lock().unwrap();
        let timestamp = turn.timestamp.to_rfc3339();
        let user_message = &turn.user_message;
        let assistant_response = &turn.assistant_response;
        let session_id = &turn.session_id;

        conn.execute(
            "INSERT INTO memory_turns (timestamp, user_message, assistant_response, session_id)
             VALUES (?1, ?2, ?3, ?4)",
            params![timestamp, user_message, assistant_response, session_id],
        )?;

        Ok(())
    }

    /// Get recent turns
    pub async fn get_recent_turns(&self, limit: usize) -> Result<Vec<MemoryTurn>, Error> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT timestamp, user_message, assistant_response, session_id
             FROM memory_turns
             ORDER BY timestamp DESC
             LIMIT ?1",
        )?;

        let turns = stmt
            .query_map([limit as i64], |row| {
                let timestamp_str: String = row.get(0)?;
                let timestamp = chrono::DateTime::parse_from_rfc3339(&timestamp_str)
                    .unwrap()
                    .with_timezone(&chrono::Utc);
                Ok(MemoryTurn {
                    timestamp,
                    user_message: row.get(1)?,
                    assistant_response: row.get(2)?,
                    session_id: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        // Reverse to get chronological order
        Ok(turns.into_iter().rev().collect())
    }

    /// Search memory
    pub async fn search(&self, query: &str) -> Result<Vec<MemoryTurn>, Error> {
        let conn = self.conn.lock().unwrap();
        let search_query = format!("{}*", query.replace(" ", " OR "));

        let mut stmt = conn.prepare(
            "SELECT m.timestamp, m.user_message, m.assistant_response, m.session_id
             FROM memory_turns m
             INNER JOIN memory_fts f ON m.id = f.rowid
             WHERE memory_fts MATCH ?1
             ORDER BY m.timestamp DESC",
        )?;

        let turns = stmt
            .query_map([&search_query], |row| {
                let timestamp_str: String = row.get(0)?;
                let timestamp = chrono::DateTime::parse_from_rfc3339(&timestamp_str)
                    .unwrap()
                    .with_timezone(&chrono::Utc);
                Ok(MemoryTurn {
                    timestamp,
                    user_message: row.get(1)?,
                    assistant_response: row.get(2)?,
                    session_id: row.get(3)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        Ok(turns)
    }

    /// Count turns
    pub async fn count(&self) -> Result<usize, Error> {
        let conn = self.conn.lock().unwrap();
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM memory_turns", [], |row| row.get(0))?;
        Ok(count as usize)
    }

    /// Clear all memory
    pub async fn clear(&self) -> Result<(), Error> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM memory_turns", [])?;
        conn.execute("DELETE FROM memory_fts", [])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[tokio::test]
    async fn test_store_operations() {
        let temp = NamedTempFile::new().unwrap();
        let store = SqliteStore::new(temp.path()).unwrap();

        // Test empty count
        let count = store.count().await.unwrap();
        assert_eq!(count, 0);

        // Store a turn
        let turn = MemoryTurn {
            timestamp: chrono::Utc::now(),
            user_message: "Hello".to_string(),
            assistant_response: "Hi".to_string(),
            session_id: "test".to_string(),
        };

        store.store_turn(&turn).await.unwrap();

        // Check count
        let count = store.count().await.unwrap();
        assert_eq!(count, 1);

        // Retrieve
        let turns = store.get_recent_turns(10).await.unwrap();
        assert_eq!(turns.len(), 1);
        assert_eq!(turns[0].user_message, "Hello");

        // Search
        let results = store.search("Hello").await.unwrap();
        assert_eq!(results.len(), 1);

        // Clear
        store.clear().await.unwrap();
        let count = store.count().await.unwrap();
        assert_eq!(count, 0);
    }
}
