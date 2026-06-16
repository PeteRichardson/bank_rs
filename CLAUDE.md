# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

`bank_rs` is a small Rust library crate implementing a simple bank account model. It is currently in an early, exploratory state with no external dependencies.

## Common commands

- Build: `cargo build`
- Run all tests: `cargo test`
- Run a single test: `cargo test test_name` (e.g. `cargo test test_create_account`)
- Run the example: `cargo run --example simple`
- Check/lint: `cargo check`, `cargo clippy`

## Architecture

The crate is organized as three core modules declared in `src/lib.rs`:

- `src/account_id.rs` — `AccountId`, a newtype wrapper around `u32` with `Display`, ordering/equality against raw `u32`, `Add<u32>`, and `From` conversions to/from `u32`.
- `src/account.rs` — `Account`, holding an `AccountId` and a `balance: f64`, with `Display`.
- `src/bank.rs` — `Bank`, holding a `name` and a `Vec<Account>`. `create_account` derives a new unique `AccountId` by scanning existing accounts for the current max ID and adding 1 (`unique_account_id`); `add_account` appends a pre-built `Account`.

Each module includes its own `#[cfg(test)] mod tests` with unit tests exercising its public API — keep new functionality covered the same way.

`examples/simple/main.rs` demonstrates basic usage: creating a `Bank`, adding accounts, and printing via `Display`.
