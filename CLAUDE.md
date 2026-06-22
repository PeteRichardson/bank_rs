# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project overview

`bank_rs` is a small Rust library crate implementing a simple bank account model. Dependencies: `log` and `rust_decimal` (runtime); `clap` and `env_logger` (dev/example only).

## Common commands

- Build: `cargo build`
- Run all tests: `cargo test`
- Run a single test: `cargo test test_name` (e.g. `cargo test test_create_account`)
- Run the example: `cargo run --example simple` (add `-d debug` to raise log verbosity)
- Check/lint: `cargo check`, `cargo clippy`

## Architecture

The crate is organized as three core modules declared in `src/lib.rs`:

- `src/account_id.rs` — `AccountId`, a public newtype wrapper around `u64` with `Display`, full ordering, `Add<u64>`, and `From` conversions to/from `u64`.
- `src/account.rs` — `Account`, a **crate-internal** struct (`pub(crate)`) holding `id: AccountId`, `name: String`, `balance: Decimal`, and `last_activity: SystemTime`. Callers never interact with `Account` directly.
- `src/bank.rs` — `Bank`, the public aggregate root. Internal state: `accounts: Vec<Account>`, `next_id: u64` (monotonic counter, starts at 1), and `name_index: BTreeMap<String, AccountId>` for O(log n) name lookups. Duplicate names keep the first registration.

### Public API on `Bank`

| Method | Notes |
|---|---|
| `new(name)` | Creates an empty bank |
| `from_accounts(name, vec[(id, name, balance)])` | Bulk-loads accounts; sets `next_id` to `max(id) + 1` |
| `create_account(name, balance) -> AccountId` | Appends and indexes a new account |
| `deposit(id, amount) -> Result<(), BankError>` | |
| `withdraw(id, amount) -> Result<(), BankError>` | Returns `InsufficientFunds` if balance would go negative |
| `summary(id) -> Option<AccountSummary>` | Single account read by ID |
| `summary_by_name(name) -> Option<AccountSummary>` | Single account read by name via `name_index` |
| `summaries() -> Vec<AccountSummary>` | All accounts |

`AccountSummary` (public) projects `id`, `name`, `balance`, `last_activity` — it is the only public view of account data.

`BankError` has two variants: `AccountNotFound` and `InsufficientFunds`.

### Logging

All mutating operations emit `info!` logs; reads emit `debug!` logs; errors emit `warn!`. Log format uses fixed-width columns: `operation  bank="…"  acct="name[id]"  bal=before->after  amt=…`. The example wires up `env_logger` and accepts `-d <level>` to control verbosity.

### Module visibility

`account` is declared `mod account` (not `pub mod`), so `Account` is crate-internal. `account_id` and `bank` are `pub mod`, making `AccountId`, `Bank`, `AccountSummary`, and `BankError` part of the public API.

Each module includes its own `#[cfg(test)] mod tests` — keep new functionality covered the same way.
