//! CLI module

use crate::{agent::Agent, code::GitRepo, llm::Config as LlmConfig, memory::Config as MemoryConfig, Config};
use anyhow::Result;
use clap::{Parser, Subcommand};

/// Codex-RS: A Rust-based coding agent
#[derive(Parser, Debug)]
#[command(name = "codex-rs")]
#[command(author = "AlphaHENG Contributors")]
#[command(version = "0.1.0")]
#[command(about = "A Rust-based coding agent combining features from Aider, Hermes Agent, and CCR-Rust", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

impl Cli {
    /// Run the CLI
    pub async fn run(&self) -> Result<()> {
        match &self.command {
            Command::Chat(args) => self.chat(args).await,
            Command::Init(args) => self.init(args).await,
            Command::Status => self.status().await,
            Command::Config(args) => self.config(args).await,
        }
    }

    async fn chat(&self, args: &ChatArgs) -> Result<()> {
        // Load configuration
        let config = if let Some(path) = &args.config {
            Config::from_file(path)?
        } else {
            Config::load_default()?
        };

        // Clone config for LLM client
        let llm_config = config.llm.clone();
        let llm_client = crate::llm::LlmClient::new(llm_config);

        let tool_registry = crate::agent::ToolRegistry::new();
        let mut agent = Agent::new(config.agent.clone(), llm_client, tool_registry, None);

        // Enable git if available
        if let Ok(_git) = GitRepo::open(".") {
            println!("Git repository detected");
        }

        // Interactive chat loop
        println!("Codex-RS v{}", env!("CARGO_PKG_VERSION"));
        println!("Connected to: {}", config.llm.endpoint);
        println!("\nType 'exit' or 'quit' to exit\n");

        let stdin = std::io::stdin();
        let stdout = std::io::stdout();
        let mut stdout_lock = stdout.lock();
        let mut reader = std::io::BufRead::lines(stdin.lock());

        loop {
            write!(stdout_lock, "> ").unwrap();
            use std::io::Write;
            stdout_lock.flush()?;

            let input = match reader.next() {
                Some(Ok(line)) => line,
                Some(Err(e)) => {
                    eprintln!("Error reading input: {}", e);
                    continue;
                }
                None => break,
            };

            let input = input.trim();
            if input.is_empty() {
                continue;
            }

            if input == "exit" || input == "quit" {
                println!("Goodbye!");
                break;
            }

            match agent.process(input).await {
                Ok(response) => {
                    println!("\n{}\n", response);
                }
                Err(e) => {
                    eprintln!("Error: {}", e);
                }
            }
        }

        Ok(())
    }

    async fn init(&self, args: &InitArgs) -> Result<()> {
        println!("Initializing Codex-RS...");

        // Create config directory
        let config_dir = directories::ProjectDirs::from("com.resmp", "AlphaHENG", "codex-rs")
            .ok_or_else(|| anyhow::anyhow!("Failed to determine config directory"))?;

        let config_dir_path = config_dir.config_dir();
        std::fs::create_dir_all(config_dir_path)?;

        // Create default config
        let config = Config::default();
        let config_path = config_dir_path.join("config.toml");

        // For now, write a simple config manually
        let config_content = r#"[llm]
endpoint = "http://127.0.0.1:3456"

[code]
max_map_tokens = 1024
git_enabled = true

[memory]
enabled = true

[agent]
max_iterations = 10
streaming = true
tool_timeout = 30
"#;

        std::fs::write(&config_path, config_content)?;
        println!("Created config at: {}", config_path.display());

        // Initialize git if needed
        if args.git && std::path::Path::new(".git").exists() {
            println!("Git repository detected");
        }

        println!("\nCodex-RS initialized successfully!");
        println!("Edit the config file to add your API keys and settings.");

        Ok(())
    }

    async fn status(&self) -> Result<()> {
        println!("Codex-RS Status");
        println!("===============");

        // Check config
        match Config::load_default() {
            Ok(config) => {
                println!("Config: Loaded");
                println!("  LLM Endpoint: {}", config.llm.endpoint);
                println!("  Memory: {}", if config.memory.enabled { "enabled" } else { "disabled" });
            }
            Err(e) => {
                println!("Config: Not found ({})", e);
                println!("Run 'codex-rs init' to create a config file.");
            }
        }

        // Check git
        match GitRepo::open(".") {
            Ok(git) => {
                println!("Git: Repository detected");
                if let Ok(branch) = git.current_branch() {
                    println!("  Branch: {}", branch);
                }
            }
            Err(_) => {
                println!("Git: Not a repository");
            }
        }

        Ok(())
    }

    async fn config(&self, args: &ConfigArgs) -> Result<()> {
        match args.action.as_str() {
            "show" => {
                match Config::load_default() {
                    Ok(config) => {
                        println!("LLM Endpoint: {}", config.llm.endpoint);
                        println!("Max Map Tokens: {}", config.code.max_map_tokens);
                        println!("Git Enabled: {}", config.code.git_enabled);
                        println!("Memory Enabled: {}", config.memory.enabled);
                        println!("Max Iterations: {}", config.agent.max_iterations);
                    }
                    Err(e) => {
                        println!("Config: Not found ({})", e);
                    }
                }
            }
            "edit" => {
                let config_dir = directories::ProjectDirs::from("com.resmp", "AlphaHENG", "codex-rs")
                    .ok_or_else(|| anyhow::anyhow!("Failed to determine config directory"))?;

                let config_path = config_dir.config_dir().join("config.toml");
                println!("Config file: {}", config_path.display());

                // Try to open in default editor
                if let Ok(editor) = std::env::var("EDITOR") {
                    println!("Opening with {}...", editor);
                    let _ = std::process::Command::new(editor).arg(&config_path).status();
                } else {
                    println!("Set EDITOR environment variable to use this command");
                }
            }
            _ => {
                println!("Unknown config action: {}", args.action);
            }
        }

        Ok(())
    }
}

use std::io::Write;

/// CLI subcommands
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Start interactive chat
    Chat(ChatArgs),

    /// Initialize Codex-RS configuration
    Init(InitArgs),

    /// Show status
    Status,

    /// Manage configuration
    Config(ConfigArgs),
}

/// Chat arguments
#[derive(Parser, Debug)]
pub struct ChatArgs {
    /// Path to config file
    #[arg(short, long)]
    pub config: Option<String>,

    /// Override model
    #[arg(short, long)]
    pub model: Option<String>,

    /// Non-interactive mode
    #[arg(short, long)]
    pub non_interactive: bool,
}

/// Init arguments
#[derive(Parser, Debug)]
pub struct InitArgs {
    /// Initialize git integration
    #[arg(short, long)]
    pub git: bool,
}

/// Config arguments
#[derive(Parser, Debug)]
pub struct ConfigArgs {
    /// Action: show, edit
    #[arg(default_value = "show")]
    pub action: String,
}
