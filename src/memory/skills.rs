//! Skills system for procedural memory

use super::Error;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Skill metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Skill {
    /// Skill ID
    pub id: String,

    /// Skill name
    pub name: String,

    /// Skill description
    pub description: String,

    /// Skill content
    pub content: String,

    /// Creation timestamp
    pub created_at: chrono::DateTime<chrono::Utc>,

    /// Last modified timestamp
    pub modified_at: chrono::DateTime<chrono::Utc>,

    /// Tags
    pub tags: Vec<String>,

    /// Usage count
    pub usage_count: usize,
}

/// Skills store
pub struct SkillStore {
    skills_dir: PathBuf,
    skills: HashMap<String, Skill>,
}

impl SkillStore {
    /// Create a new skills store
    pub fn new(skills_dir: PathBuf) -> Result<Self, Error> {
        // Create directory if it doesn't exist
        std::fs::create_dir_all(&skills_dir)?;

        let mut store = SkillStore {
            skills_dir,
            skills: HashMap::new(),
        };

        store.load_skills()?;

        Ok(store)
    }

    /// Load all skills from disk
    fn load_skills(&mut self) -> Result<(), Error> {
        let entries = std::fs::read_dir(&self.skills_dir)?;

        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) == Some("json") {
                if let Ok(skill) = self.load_skill_from_file(&path) {
                    self.skills.insert(skill.id.clone(), skill);
                }
            }
        }

        Ok(())
    }

    /// Load a skill from a file
    fn load_skill_from_file(&self, path: &Path) -> Result<Skill, Error> {
        let content = std::fs::read_to_string(path)?;
        let skill: Skill = serde_json::from_str(&content)?;
        Ok(skill)
    }

    /// Save a skill to disk
    fn save_skill_to_file(&self, skill: &Skill) -> Result<(), Error> {
        let path = self.skills_dir.join(format!("{}.json", skill.id));
        let content = serde_json::to_string_pretty(skill)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// Add or update a skill
    pub fn upsert_skill(&mut self, skill: Skill) -> Result<(), Error> {
        let id = skill.id.clone();
        self.save_skill_to_file(&skill)?;
        self.skills.insert(id, skill);
        Ok(())
    }

    /// Get a skill by ID
    pub fn get_skill(&self, id: &str) -> Option<&Skill> {
        self.skills.get(id)
    }

    /// Get all skills
    pub fn all_skills(&self) -> Vec<&Skill> {
        self.skills.values().collect()
    }

    /// Search skills by query
    pub fn search(&self, query: &str) -> Vec<&Skill> {
        let query_lower = query.to_lowercase();
        self.skills
            .values()
            .filter(|s| {
                s.name.to_lowercase().contains(&query_lower)
                    || s.description.to_lowercase().contains(&query_lower)
                    || s.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
            })
            .collect()
    }

    /// Delete a skill
    pub fn delete_skill(&mut self, id: &str) -> Result<(), Error> {
        if let Some(skill) = self.skills.remove(id) {
            let path = self.skills_dir.join(format!("{}.json", id));
            std::fs::remove_file(path)?;
        }
        Ok(())
    }

    /// Increment usage count for a skill
    pub fn record_usage(&mut self, id: &str) -> Result<(), Error> {
        if let Some(skill) = self.skills.remove(id) {
            let mut updated = skill.clone();
            updated.usage_count += 1;
            self.save_skill_to_file(&updated)?;
            self.skills.insert(id.to_string(), updated);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skill_store() {
        let temp = tempfile::TempDir::unwrap();
        let mut store = SkillStore::new(temp.path().to_path_buf()).unwrap();

        let skill = Skill {
            id: "test-skill".to_string(),
            name: "Test Skill".to_string(),
            description: "A test skill".to_string(),
            content: "Do something".to_string(),
            created_at: chrono::Utc::now(),
            modified_at: chrono::Utc::now(),
            tags: vec!["test".to_string()],
            usage_count: 0,
        };

        store.upsert_skill(skill.clone()).unwrap();

        let retrieved = store.get_skill("test-skill").unwrap();
        assert_eq!(retrieved.name, "Test Skill");

        let results = store.search("test");
        assert_eq!(results.len(), 1);

        store.record_usage("test-skill").unwrap();
        let updated = store.get_skill("test-skill").unwrap();
        assert_eq!(updated.usage_count, 1);

        store.delete_skill("test-skill").unwrap();
        assert!(store.get_skill("test-skill").is_none());
    }
}
