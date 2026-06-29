# Codex-RS

A Rust-based coding agent that combines features from Aider, Hermes Agent, and CCR-Rust.

## Vision

Build a fast, reliable coding agent in Rust that:
- Uses CCR-Rust as the LLM routing backend
- Incorporates Aider's code understanding (repomap, git integration)
- Adds Hermes Agent's learning/memory/skills system
- Integrates with AlphaHENG's task orchestration

## Features

### Phase 1 (MVP)
- [x] Basic CLI with chat interface
- [x] CCR-Rust HTTP integration
- [x] Simple tool execution (file edit, run command)
- [x] Git operations (status, diff, commit)

### Phase 2 (Code Understanding)
- [ ] Repomap implementation with tree-sitter
- [ ] AST-based tag extraction
- [ ] Context building with file selection
- [ ] Token counting and optimization

### Phase 3 (Memory & Skills)
- [x] SQLite-based memory provider
- [x] Skills system with CRUD
- [x] FTS search across sessions
- [ ] User modeling

### Phase 4 (Advanced Features)
- [ ] TUI with streaming
- [ ] Multi-platform backends (SSH, Docker)
- [ ] MCP integration
- [ ] AlphaHENG fleet integration

## Building

```bash
cd contrib/codex-rs
cargo build --release
```

## Running

```bash
# Initialize configuration
cargo run -- init

# Start chat (requires CCR-Rust running)
cargo run -- chat

# Show status
cargo run -- status
```

## Configuration

Codex-RS reads configuration from:
- `~/.config/codex-rs/config.toml` (Linux)
- `~/Library/Application Support/codex-rs/config.toml` (macOS)
- `%APPDATA%\codex-rs\config.toml` (Windows)

Example configuration:

```toml
[llm]
endpoint = "http://127.0.0.1:3456"
model = "deepseek-chat"
timeout = 120
streaming = true

[code]
max_map_tokens = 1024
git_enabled = true
ignore_paths = []

[memory]
enabled = true
db_path = "~/.local/share/codex-rs/memory.db"
skills_dir = "~/.local/share/codex-rs/skills"

[agent]
max_iterations = 10
streaming = true
tool_timeout = 30
```

## Architecture

See [ARCHITECTURE.md](ARCHITECTURE.md) for detailed design documentation.

## Module Structure

```
src/
├── agent/      # Agent orchestration
├── code/       # Code understanding (git, repomap)
├── llm/        # LLM client with CCR-Rust integration
├── memory/     # Memory and skills system
├── cli/        # Command-line interface
└── tui/        # Terminal UI (optional feature)
```

## Integration with AlphaHENG

1. Start CCR-Rust: `ccr-rust start`
2. Run Codex-RS: `codex-rs chat`
3. Codex-RS will route LLM requests through CCR-Rust

## Dependencies

- Rust 1.85+ (2024 edition)
- CCR-Rust running on port 3456 (default)
- Git repository (optional)

## License

AGPL-3.0-or-later. See [LICENSE](../LICENSE).

## Contributing

See AlphaHENG's contributing guidelines.
