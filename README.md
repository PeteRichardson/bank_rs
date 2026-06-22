# bank_rs

> _A minimal Rust library for managing bank accounts._

`bank_rs` is a small library crate that models a bank holding named accounts with decimal balances. It demonstrates the aggregate root pattern — all account mutations go through `Bank`, which keeps a monotonic ID counter and a name index alongside the account list. Balances use `rust_decimal::Decimal` to avoid floating-point precision issues. Structured logging is built in via the `log` facade; callers configure the backend.

This is an exploratory project, not a production-grade financial library.

<!-- 🖊 TODO: Set project status — delete the others:
> **Status:** Active development — APIs may change between minor versions.
> **Status:** Experimental / proof-of-concept — use at your own risk.
-->

---

## Table of Contents

- [Features](#features)
- [Prerequisites](#prerequisites)
- [Installation](#installation)
- [Quick Start](#quick-start)
- [API Overview](#api-overview)
- [Logging](#logging)
- [Example Binary](#example-binary)
- [Known Limitations](#known-limitations)
- [Contributing](#contributing)

---

## Features

- **Exact decimal arithmetic** — balances stored as `rust_decimal::Decimal`, not `f64`
- **Dual lookup** — accounts addressable by opaque `AccountId` or by name (O(log n) via `BTreeMap`)
- **Structured logging** — every mutation emits `info!` / `warn!` log records with fixed-width fields; reads emit `debug!`
- **Aggregate root** — `Bank` owns all account state; `Account` is never exposed directly

---

## Prerequisites

- **Rust** 1.56 or later (2021 edition)

No system libraries required.

---

## Installation

Not published to crates.io. Add directly from the local path:

```toml
# Cargo.toml
[dependencies]
bank_rs    = { path = "../bank_rs" }
rust_decimal = "1"
```

Or clone and build:

```sh
git clone <repo-url>
cd bank_rs
cargo build
```

<!-- 🖊 TODO: Add repo URL above once a remote is configured. -->

---

## Quick Start

```rust
use bank_rs::bank::{Bank, BankError};
use bank_rs::account_id::AccountId;
use rust_decimal::Decimal;

fn main() -> Result<(), BankError> {
    let mut bank = Bank::new("First National");

    let checking = bank.create_account("checking", Decimal::from(500));
    let savings  = bank.create_account("savings",  Decimal::from(1_000));

    bank.deposit(checking, Decimal::from(250))?;
    bank.withdraw(savings, Decimal::from(100))?;

    // Look up by ID
    let s = bank.summary(checking).unwrap();
    println!("{}", s); // Account(1): name="checking" balance = $750.00

    // Look up by name
    let s = bank.summary_by_name("savings").unwrap();
    println!("{}", s); // Account(2): name="savings" balance = $900.00

    Ok(())
}
```

---

## API Overview

### `Bank`

| Method | Signature | Notes |
|--------|-----------|-------|
| `new` | `fn new(name: &str) -> Self` | Creates an empty bank |
| `from_accounts` | `fn from_accounts(name: &str, accounts: Vec<(AccountId, String, Decimal)>) -> Self` | Bulk-loads; sets `next_id` to `max(id) + 1` |
| `create_account` | `fn create_account(&mut self, name: &str, balance: Decimal) -> AccountId` | `#[must_use]` — retain the returned ID |
| `deposit` | `fn deposit(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError>` | |
| `withdraw` | `fn withdraw(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError>` | Fails with `InsufficientFunds` if balance would go negative |
| `summary` | `fn summary(&self, id: AccountId) -> Option<AccountSummary>` | Point-in-time snapshot by ID |
| `summary_by_name` | `fn summary_by_name(&self, name: &str) -> Option<AccountSummary>` | Snapshot by name; first-registered wins on duplicates |
| `summaries` | `fn summaries(&self) -> Vec<AccountSummary>` | All accounts in insertion order |

### `AccountSummary`

The only public view of account data. Fields: `id: AccountId`, `name: String`, `balance: Decimal`, `last_activity: SystemTime`. Implements `Display`.

### `AccountId`

Opaque `u64` newtype. Implements `From<u64>`, `From<AccountId> -> u64`, `Add<u64>`, `Display`, and the standard ordering traits.

### `BankError`

```rust
pub enum BankError {
    AccountNotFound,
    InsufficientFunds,
}
```

Implements `std::error::Error` and `Display`.

---

## Logging

`bank_rs` uses the [`log`](https://docs.rs/log) facade. Wire up any compatible backend in your binary or test harness; the library itself emits no output.

Log levels used:

| Level | When |
|-------|------|
| `info` | Every mutating operation (`create_account`, `deposit`, `withdraw`, `from_accounts`) |
| `debug` | Every read (`summary`, `summaries`, internal find calls) |
| `warn` | Error paths (`AccountNotFound`, `InsufficientFunds`) |

Log records use fixed-width columns:
```
bank::deposit        bank="First National" acct="checking  [  1]" bal=    500.00->    750.00 amt=    250.00
```

---

## Example Binary

`examples/simple/main.rs` demonstrates the full API with `env_logger` as the logging backend:

```sh
cargo run --example simple          # default log level: info
cargo run --example simple -- -d debug  # raise to debug
```

The `-d` flag accepts any [`log::LevelFilter`](https://docs.rs/log/latest/log/enum.LevelFilter.html) value: `error`, `warn`, `info`, `debug`, `trace`.

---

## Known Limitations

- **No negative-amount guard on deposits** — passing a negative `Decimal` to `deposit` decrements the balance without error.
- **Name lookup only by exact string** — no fuzzy or case-insensitive matching.
- **In-memory only** — no persistence layer; state is lost when `Bank` is dropped.
- **`find_mut_by_name` not yet exposed publicly** — mutable name-based operations exist internally (`#[allow(dead_code)]`) but are not part of the public API yet.

<!-- 🖊 TODO: Review and expand as the project grows. -->

---

## Contributing

```sh
git clone <repo-url>
cd bank_rs
cargo test
cargo clippy
```

<!-- 🖊 TODO: Add repo URL, and a CONTRIBUTING.md if contribution guidelines grow beyond this. -->

---

## License

<!-- 🖊 TODO: Add a LICENSE file. Common choices for Rust projects: MIT, Apache-2.0, or MIT/Apache-2.0 dual. -->

No license file is present. All rights reserved until one is added.
