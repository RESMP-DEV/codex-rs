//! Git integration

use super::Error;
use git2::{
    DiffFormat, DiffOptions, Repository, Status, StatusOptions,
};
use std::path::{Path, PathBuf};

/// Git repository wrapper
pub struct GitRepo {
    repo: Repository,
    path: PathBuf,
}

impl GitRepo {
    /// Open a git repository
    pub fn open(path: impl AsRef<Path>) -> Result<Self, Error> {
        let path = path.as_ref();
        let repo = Repository::discover(path)
            .map_err(|e| Error::Git(format!("Failed to open repository: {}", e)))?;

        let workdir = repo
            .workdir()
            .ok_or_else(|| Error::Git("Repository has no workdir".to_string()))?
            .to_path_buf();

        Ok(GitRepo { repo, path: workdir })
    }

    /// Get the repository path
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Check if repository is clean
    pub fn is_clean(&self) -> Result<bool, Error> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(false);

        let statuses = self
            .repo
            .statuses(Some(&mut opts))
            .map_err(|e| Error::Git(format!("Failed to get status: {}", e)))?;

        Ok(statuses.is_empty())
    }

    /// Get repository status
    pub async fn status(&self) -> Result<String, Error> {
        let mut opts = StatusOptions::new();
        opts.include_untracked(true);

        let statuses = self
            .repo
            .statuses(Some(&mut opts))
            .map_err(|e| Error::Git(format!("Failed to get status: {}", e)))?;

        if statuses.is_empty() {
            return Ok("Clean working directory".to_string());
        }

        let mut result = String::new();
        for entry in statuses.iter() {
            let path = entry
                .path()
                .unwrap_or("???")
                .to_string();
            let status = entry.status();
            let status_str = status_to_string(status);
            result.push_str(&format!("{} {}\n", status_str, path));
        }

        Ok(result)
    }

    /// Get diff
    pub async fn diff(&self, path: Option<&str>) -> Result<String, Error> {
        let mut diff_opts = DiffOptions::new();

        let tree = self
            .repo
            .head()
            .and_then(|h| h.peel_to_tree())
            .map_err(|e| Error::Git(format!("Failed to get HEAD: {}", e)))?;

        let diff = if let Some(p) = path {
            self.repo
                .diff_tree_to_workdir(Some(&tree.into()), Some(Path::new(p)))
                .map_err(|e| Error::Git(format!("Failed to get diff: {}", e)))?
        } else {
            self.repo
                .diff_tree_to_workdir(Some(&tree.into()), None)
                .map_err(|e| Error::Git(format!("Failed to get diff: {}", e)))?
        };

        let mut result = String::new();

        diff.print(DiffFormat::Patch, |delta, _hunk_diff| {
            result.push_str(&format!("{}\n", delta.status().char()));
            Ok(true)
        })
        .map_err(|e| Error::Git(format!("Failed to print diff: {}", e)))?;

        Ok(result)
    }

    /// Stage changes
    pub async fn add(&self, path: &str) -> Result<(), Error> {
        let mut index = self
            .repo
            .index()
            .map_err(|e| Error::Git(format!("Failed to get index: {}", e)))?;

        index
            .add_path(Path::new(path))
            .map_err(|e| Error::Git(format!("Failed to stage: {}", e)))?;

        index
            .write()
            .map_err(|e| Error::Git(format!("Failed to write index: {}", e)))?;

        Ok(())
    }

    /// Commit changes
    pub async fn commit(&self, message: &str) -> Result<String, Error> {
        let tree = self
            .repo
            .index()
            .and_then(|mut index| {
                index.write()?;
                index.write_tree()
            })
            .and_then(|tree_id| self.repo.find_tree(tree_id))
            .map_err(|e| Error::Git(format!("Failed to create tree: {}", e)))?;

        let signature = self
            .repo
            .signature()
            .or_else(|_| git2::Signature::now("Codex-RS", "codex@resmp.dev"))
            .map_err(|e| Error::Git(format!("Failed to get signature: {}", e)))?;

        let head = self
            .repo
            .head()
            .map_err(|e| Error::Git(format!("Failed to get HEAD: {}", e)))?;

        let parent_commit = head
            .peel_to_commit()
            .map_err(|e| Error::Git(format!("Failed to get parent commit: {}", e)))?;

        let oid = self
            .repo
            .commit(
                Some("HEAD"),
                &signature,
                &signature,
                message,
                &tree,
                &[&parent_commit],
            )
            .map_err(|e| Error::Git(format!("Failed to commit: {}", e)))?;

        Ok(oid.to_string())
    }

    /// Get current branch name
    pub fn current_branch(&self) -> Result<String, Error> {
        let head = self
            .repo
            .head()
            .map_err(|e| Error::Git(format!("Failed to get HEAD: {}", e)))?;

        let branch_name = head
            .shorthand()
            .ok_or_else(|| Error::Git("Failed to get branch name".to_string()))?;

        Ok(branch_name.to_string())
    }
}

/// Convert git status to string representation
fn status_to_string(status: Status) -> &'static str {
    if status.is_index_new() {
        "A"
    } else if status.is_index_modified() {
        "M"
    } else if status.is_index_deleted() {
        "D"
    } else if status.is_index_renamed() {
        "R"
    } else if status.is_index_typechange() {
        "T"
    } else if status.is_wt_new() {
        "??"
    } else if status.is_wt_modified() {
        " M"
    } else if status.is_wt_deleted() {
        " D"
    } else {
        "?"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_git_status() {
        let temp = TempDir::new().unwrap();
        let repo_path = temp.path();

        // Initialize a repo
        Repository::init(repo_path).unwrap();

        let git_repo = GitRepo::open(repo_path).unwrap();
        let status = git_repo.status().await.unwrap();

        assert!(status.contains("Clean"));
    }

    #[tokio::test]
    async fn test_current_branch() {
        let temp = TempDir::new().unwrap();
        let repo_path = temp.path();

        // Initialize a repo
        let repo = Repository::init(repo_path).unwrap();
        // Create initial commit
        let tree = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree).unwrap();
        let sig = repo.signature().unwrap();
        repo.commit(Some("HEAD"), &sig, &sig, "Initial", &tree, &[])
            .unwrap();

        let git_repo = GitRepo::open(repo_path).unwrap();
        let branch = git_repo.current_branch().unwrap();

        // Should be on main or master depending on git version
        assert!(branch == "main" || branch == "master");
    }
}
