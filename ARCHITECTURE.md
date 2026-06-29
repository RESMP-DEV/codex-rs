# Codex-RS Architecture

A Rust-based coding agent that combines features from Aider, Hermes Agent, and CCR-Rust.

## Vision

Build a fast, reliable coding agent in Rust that:
- Uses CCR-Rust as the LLM routing backend
- Incorporates Aider's code understanding (repomap, git integration)
- Adds Hermes Agent's learning/memory/skills system
- Integrates with AlphaHENG's task orchestration

## Core Components

### 1. LLM Backend (CCR-Rust Integration)

**Purpose**: Route LLM requests to appropriate providers

**Features**:
- Multi-protocol support (Anthropic, OpenAI)
- Tiered routing with automatic failover
- Cost routing by traffic class
- Token counting and metrics
- MCP aggregation

**Integration**: Use existing CCR-Rust as a library or HTTP service

### 2. Code Understanding Module (Aider-inspired)

**Purpose**: Understand and map codebase structure

**Features**:
- **Repomap**: AST-based code tagging and context extraction
- **Git integration**: Commit tracking, diff generation, blame
- **Language detection**: Multi-language support via tree-sitter
- **File importance**: Filter important files for context
- **Caching**: SQLite-based tag caching

**Rust Implementation**:
- `tree-sitter` for parsing
- `git2` for Git operations
- `rusqlite` for caching
- Custom tag extraction and token counting

### 3. Memory & Skills System (Hermes-inspired)

**Purpose**: Persistent learning and procedural memory

**Features**:
- **Memory provider**: User modeling, conversation history
- **Skills system**: Procedural memory with self-improvement
- **FTS search**: Full-text search across sessions
- **Nudges**: Periodic memory consolidation

**Rust Implementation**:
- `sqlite` with FTS5 for search
- `tantivy` for advanced indexing
- `serde` for skill serialization
- `tokio` for async operations

### 4. Agent Core

**Purpose**: Orchestrate all components into a cohesive agent

**Features**:
- **Tool registry**: Dynamic tool registration and execution
- **Prompt builder**: Context assembly with repomap + memory
- **Task executor**: Run edits, verification, and recovery
- **Streaming**: Real-time response streaming

**Rust Implementation**:
- `tokio` for async runtime
- `axum` for HTTP server
- `tower` for middleware
- Custom tool execution framework

### 5. CLI & TUI

**Purpose**: User interface

**Features**:
- **CLI**: Command-line interface with subcommands
- **TUI**: Terminal UI with multiline editing, history
- **Multiplatform**: Support for local, SSH, Docker backends

**Rust Implementation**:
- `clap` for CLI
- `ratatui` for TUI
- `crossterm` for terminal handling
- `reedline` for input editing

## Data Flow

```
User Input
    │
    ▼
┌─────────────────────────────────────────────────────────────┐
│  CLI/TUI Frontend                                            │
└─────────────────────────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────────────────────────┐
│  Agent Core                                                  │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐     │
│  │ Prompt       │  │ Tool         │  │ Task         │     │
│  │ Builder      │  │ Registry     │  │ Executor     │     │
│  └──────────────┘  └──────────────┘  └──────────────┘     │
└─────────────────────────────────────────────────────────────┘
    │                 │                    │
    ▼                 ▼                    ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│ Memory/      │ │ Code         │ │ LLM          │
│ Skills       │ │ Understanding│ │ Backend      │
│              │ │ (Repomap)    │ │ (CCR-Rust)   │
└──────────────┘ └──────────────┘ └──────────────┘
```

## Module Structure

```
codex-rs/
├── Cargo.toml
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library root
│   ├── agent/
│   │   ├── mod.rs
│   │   ├── core.rs          # Agent core orchestration
│   │   ├── prompt.rs        # Prompt building
│   │   ├── tools.rs         # Tool registry
│   │   └── executor.rs      # Task execution
│   ├── code/
│   │   ├── mod.rs
│   │   ├── repomap.rs       # AST-based code mapping
│   │   ├── git.rs           # Git integration
│   │   └── languages.rs     # Language detection
│   ├── memory/
│   │   ├── mod.rs
│   │   ├── provider.rs      # Memory provider interface
│   │   ├── skills.rs        # Skills system
│   │   └── store.rs         # SQLite/FTS backend
│   ├── llm/
│   │   ├── mod.rs
│   │   ├── client.rs        # LLM client
│   │   └── ccr.rs           # CCR-Rust integration
│   ├── cli/
│   │   ├── mod.rs
│   │   └── commands.rs      # CLI subcommands
│   └── tui/
│       ├── mod.rs
│       └── app.rs           # Terminal UI
├── tests/
└── docs/
```

## Integration with AlphaHENG

1. **Task submission**: Codex-RS can be a task worker in AlphaHENG fleets
2. **CCR-Rust backend**: Share CCR-Rust instance with AlphaHENG
3. **Config integration**: Use AlphaHENG's config patterns
4. **Metrics**: Export Prometheus metrics for AlphaHENG dashboards

## Phased Implementation

### Phase 1: Foundation (MVP)
- Basic CLI with chat interface
- CCR-Rust HTTP integration
- Simple tool execution (file edit, run command)
- Git operations (status, diff, commit)

### Phase 2: Code Understanding
- Repomap implementation with tree-sitter
- AST-based tag extraction
- Context building with file selection
- Token counting and optimization

### Phase 3: Memory & Skills
- SQLite-based memory provider
- Skills system with CRUD
- FTS search across sessions
- User modeling with Honcho-inspired profiles

### Phase 4: Advanced Features
- TUI with streaming
- Multi-platform backends (SSH, Docker)
- MCP integration
- AlphaHENG fleet integration

## Dependencies

```toml
[dependencies]
# Async runtime
tokio = { version = "1", features = ["full"] }
# HTTP client/server
reqwest = { version = "0.12", features = ["json", "stream"] }
axum = "0.7"
# CLI
clap = { version = "4", features = ["derive"] }
# TUI
ratatui = "0.28"
crossterm = "0.28"
reedline = "0.36"
# Git
git2 = "0.19"
# Parsing
tree-sitter = "0.24"
# Database
rusqlite = { version = "0.32", features = ["bundled"] }
tantivy = "0.22"
# Serialization
serde = { version = "1", features = ["derive"] }
serde_json = "1"
# Logging
tracing = "0.1"
tracing-subscriber = "0.3"
# Error handling
anyhow = "1"
thiserror = "1"
```

## Design Principles

1. **Rust-native**: Leverage Rust's safety and performance
2. **Modular**: Clear separation of concerns
3. **Async-first**: Non-blocking I/O throughout
4. **Observable**: Metrics and tracing built-in
5. **Testable**: Unit and integration tests
6. **Documented**: Clear API docs and examples
