//! Language detection and tree-sitter integration

use std::path::Path;

/// Programming language
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    /// Python
    Python,

    /// Rust
    Rust,

    /// JavaScript
    JavaScript,

    /// TypeScript
    TypeScript,

    /// Go
    Go,

    /// C/C++
    C,

    /// C++
    Cpp,

    /// Bash/Shell
    Bash,

    /// Unknown
    Unknown,
}

impl Language {
    /// Detect language from file extension
    pub fn from_path(path: impl AsRef<Path>) -> Self {
        let path = path.as_ref();
        let ext = path.extension().and_then(|e| e.to_str());

        match ext {
            Some("py") => Language::Python,
            Some("rs") => Language::Rust,
            Some("js") | Some("mjs") => Language::JavaScript,
            Some("ts") => Language::TypeScript,
            Some("go") => Language::Go,
            Some("c") | Some("h") => Language::C,
            Some("cpp") | Some("cc") | Some("cxx") | Some("hpp") | Some("hxx") => Language::Cpp,
            Some("sh") | Some("bash") => Language::Bash,
            _ => {
                // Check for specific filenames
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    match name {
                        "Makefile" => Language::Bash,
                        "Dockerfile" => Language::Bash,
                        _ => Language::Unknown,
                    }
                } else {
                    Language::Unknown
                }
            }
        }
    }

    /// Get the language name
    pub fn name(&self) -> &str {
        match self {
            Language::Python => "Python",
            Language::Rust => "Rust",
            Language::JavaScript => "JavaScript",
            Language::TypeScript => "TypeScript",
            Language::Go => "Go",
            Language::C => "C",
            Language::Cpp => "C++",
            Language::Bash => "Bash",
            Language::Unknown => "Unknown",
        }
    }

    /// Check if a file is likely to be code
    pub fn is_code_file(path: impl AsRef<Path>) -> bool {
        !matches!(Self::from_path(path), Language::Unknown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_python_detection() {
        assert_eq!(Language::from_path("test.py"), Language::Python);
        assert_eq!(Language::from_path("/path/to/script.py"), Language::Python);
    }

    #[test]
    fn test_rust_detection() {
        assert_eq!(Language::from_path("main.rs"), Language::Rust);
        assert_eq!(Language::from_path("lib.rs"), Language::Rust);
    }

    #[test]
    fn test_javascript_detection() {
        assert_eq!(Language::from_path("app.js"), Language::JavaScript);
        assert_eq!(Language::from_path("module.mjs"), Language::JavaScript);
    }

    #[test]
    fn test_typescript_detection() {
        assert_eq!(Language::from_path("app.ts"), Language::TypeScript);
    }

    #[test]
    fn test_unknown_detection() {
        assert_eq!(Language::from_path("data.txt"), Language::Unknown);
        assert_eq!(Language::from_path("image.png"), Language::Unknown);
    }

    #[test]
    fn test_is_code_file() {
        assert!(Language::is_code_file("script.py"));
        assert!(Language::is_code_file("main.rs"));
        assert!(!Language::is_code_file("data.json"));
    }
}
