# Codex-RS Repository Guide

`CLAUDE.md` is a symlink to this file. Update this file first when a shared agent-facing rule changes.

## Project Scope

Codex-RS is a Rust-based coding agent that combines features from Aider (code understanding), Hermes Agent (memory/skills), and CCR-Rust (LLM routing). It provides a fast, reliable coding agent for AlphaHENG fleets.

## Environment and Setup

Use the Rust-native workflow:

```bash
cargo build --release
cargo test
cargo run -- init
cargo run -- chat
```

After code changes, run `cargo install --path . --force` to keep the installed binary in sync.

## Repository Layout

Important files and areas:

- `src/main.rs` — CLI entry point
- `src/lib.rs` — Library root with public API
- `src/agent/` — Agent orchestration (core, tools, executor, prompt)
- `src/code/` — Code understanding (git, repomap, languages)
- `src/llm/` — LLM client with CCR-Rust integration
- `src/memory/` — Memory provider and skills system
- `src/cli/` — Command-line interface
- `src/tui/` — Terminal UI (optional feature)
- `tests/` — Integration tests

## Working Rules

Keep these invariants intact:

- Use CCR-Rust for all LLM routing; do not implement direct provider clients
- Git operations should fail gracefully when not in a repository
- Memory operations are async-wrapped but SQLite is synchronous
- Tool execution must respect timeout configuration
- All errors should propagate through the `Result<T>` type

## Common Change Patterns

For new tools:
- Implement in `agent/executor.rs` for built-in tools
- Or register via `ToolRegistry` for custom tools

For new language support:
- Add tree-sitter parser to `Cargo.toml`
- Add language detection in `code/languages.rs`

For LLM changes:
- Modify `llm/ccr.rs` for protocol changes
- Update `llm/client.rs` for API changes

## Validation Expectations

Run at least the relevant unit or integration tests for the area you changed:
- `cargo test` for unit tests
- `cargo run -- chat` for manual testing
- Check CCR-Rust connectivity with `cargo run -- status`

## Pitfalls

Watch out for these recurring mistakes:
- Forgetting to update Cargo.lock after dependency changes
- Blocking async operations in the agent loop
- Not handling UTF-8 correctly in file operations
- Forgetting to call `cargo install --path . --force` after changes

## File Growth Policy

This repo enforces a SLOC ratchet. Split files when they accumulate multiple independent concerns.

## Dependencies

- CCR-Rust running on port 3456 (default)
- Git repository (optional but recommended)
- Rust 1.85+ (2024 edition)

## Integration with AlphaHENG

Codex-RS is designed to work as an AlphaHENG task worker:
- Uses shared CCR-Rust instance
- Can submit tasks through AlphaHENG coordinator
- Exposes metrics for fleet monitoring
