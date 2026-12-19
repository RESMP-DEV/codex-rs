<!-- openrabbit:review-template v1 -->
# Review rules for RESMP-DEV/codex-rs

## What matters

- Review RESMP-DEV/codex-rs as the source of truth for a Rust coding agent combining Aider code understanding, Hermes Agent memory and CCR-Rust routing.
- A change under `src/llm/` keeps all LLM routing on CCR-Rust; `src/llm/ccr.rs` owns protocol changes and `src/llm/client.rs` owns API changes.
- A change under `src/agent/` keeps tool execution respecting the timeout configuration.
- A change under `src/memory/` keeps memory operations async-wrapped around the synchronous SQLite layer.
- A change that can fail keeps the error propagating through `Result<T>`.

## Blocking

- A change that adds a direct provider client instead of routing through CCR-Rust.
- A dependency change without a matching `Cargo.lock` update.
- A change that swallows an error instead of propagating it through `Result<T>`.
- A change that blocks the async agent loop.

## Accepted

- Rebuilding the installed binary with `cargo install --path . --force` is an operator follow-up after a change, not a review finding; owner `AGENTS.md`.
- `src/tui/` is an optional feature; owner `AGENTS.md`.
- Git operations fail gracefully when not run inside a repository; owner `AGENTS.md`.

## Severity calibration

- **critical:** Data loss, a credential or private data leaking, a guard bypassed.
- **high:** A contract the repository depends on is broken.
- **medium:** A real gap that does not break the contract: a missing test, a missing co-change.
- **low:** Clarity and maintainability with no behavioral defect.

## Verification

- `cargo test` passes on the change, with its exit code in the PR body.
- `cargo build --release` succeeds on the change.
- `cargo run -- status` confirms CCR-Rust connectivity on port 3456 when routing code changes.
