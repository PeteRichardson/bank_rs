use crate::account::Account;
use crate::account_id::AccountId;
use log::{debug, info, warn};
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::fmt;
use std::time::SystemTime;

/// Errors that can arise from mutating bank operations.
#[derive(Debug)]
pub enum BankError {
    AccountNotFound,
    InsufficientFunds,
}

impl fmt::Display for BankError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BankError::AccountNotFound => write!(f, "account not found"),
            BankError::InsufficientFunds => write!(f, "insufficient funds"),
        }
    }
}

impl std::error::Error for BankError {}

/// A point-in-time snapshot of an account, returned by the `summary*` methods.
///
/// This is the only public view of account data; [`Account`] itself is crate-internal.
pub struct AccountSummary {
    pub id: AccountId,
    pub name: String,
    pub balance: Decimal,
    pub last_activity: SystemTime,
}

impl fmt::Display for AccountSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "\tAccount({}): name=\"{}\" balance = ${:.2}",
            self.id, self.name, self.balance
        )
    }
}

/// Aggregate root for the bank domain; owns all [`Account`] state.
#[derive(Debug)]
pub struct Bank {
    pub name: String,
    accounts: Vec<Account>,
    next_id: u64,                            // monotonic counter; avoids scanning for max ID on every create
    name_index: BTreeMap<String, AccountId>, // first registration wins when two accounts share a name
}

impl Bank {
    /// Creates an empty bank with no accounts.
    pub fn new(name: &str) -> Self {
        info!("{:<20} bank=\"{}\"", "bank::new", name);
        Self {
            name: name.to_string(),
            accounts: vec![],
            next_id: 1,
            name_index: BTreeMap::new(),
        }
    }

    /// Bulk-loads a bank from an existing set of accounts.
    ///
    /// `next_id` is derived from `max(id) + 1` so subsequent `create_account`
    /// calls never collide with the loaded IDs.
    pub fn from_accounts(name: &str, accounts: Vec<(AccountId, String, Decimal)>) -> Self {
        let next_id = accounts
            .iter()
            .map(|(id, _, _)| u64::from(*id))
            .max()
            .unwrap_or(0)
            + 1;
        info!(
            "{:<20} bank=\"{}\" count={} next_id={}",
            "bank::from_accounts",
            name,
            accounts.len(),
            next_id
        );
        for (id, acct_name, bal) in &accounts {
            info!(
                "{:<20} bank=\"{}\" acct=\"{:<10}[{:>3}]\" bal={:>10.2}",
                "bank::from_accounts", name, acct_name, id, bal
            );
        }
        let mut name_index = BTreeMap::new();
        for (id, acct_name, _) in &accounts {
            name_index.entry(acct_name.clone()).or_insert(*id);
        }
        Self {
            name: name.to_string(),
            accounts: accounts
                .into_iter()
                .map(|(id, acct_name, bal)| Account::new(id, acct_name, bal))
                .collect(),
            next_id,
            name_index,
        }
    }

    /// Creates and registers a new account, returning its assigned `AccountId`.
    ///
    /// The returned ID is the only handle for later deposits, withdrawals, and
    /// ID-based lookups — callers must retain it (`#[must_use]` enforces this).
    #[must_use]
    pub fn create_account(&mut self, name: &str, balance: Decimal) -> AccountId {
        let id = AccountId::from(self.next_id);
        self.next_id += 1;
        self.accounts.push(Account::new(id, name.to_string(), balance));
        self.name_index.entry(name.to_string()).or_insert(id);
        info!(
            "{:<20} bank=\"{}\" acct=\"{:<10}[{:>3}]\" bal={:>10.2}->{:>10.2}",
            "bank::create_account",
            self.name,
            name,
            id,
            Decimal::ZERO,
            balance
        );
        id
    }

    /// Deposits `amount` into the account identified by `id`.
    ///
    /// Returns [`BankError::AccountNotFound`] if no account has that ID.
    pub fn deposit(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError> {
        match self.find_mut_by_id(id) {
            None => {
                warn!(
                    "{:<20} bank=\"{}\" id={:>4} account_not_found         amount={:>10.2}",
                    "bank::deposit", self.name, id, amount
                );
                Err(BankError::AccountNotFound)
            }
            Some(account) => {
                let name = account.name.clone();
                let before = account.balance;
                account.balance += amount;
                account.last_activity = SystemTime::now();
                let after = account.balance;
                info!(
                    "{:<20} bank=\"{}\" acct=\"{:<10}[{:>3}]\" bal={:>10.2}->{:>10.2} amt={:>10.2}",
                    "bank::deposit", self.name, name, id, before, after, amount
                );
                Ok(())
            }
        }
    }

    /// Withdraws `amount` from the account identified by `id`.
    ///
    /// Returns [`BankError::AccountNotFound`] if the account does not exist, or
    /// [`BankError::InsufficientFunds`] if the balance would go negative.
    pub fn withdraw(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError> {
        match self.find_mut_by_id(id) {
            None => {
                warn!(
                    "{:<20} bank=\"{}\" id={:>4} account_not_found         amount={:>10.2}",
                    "bank::withdraw", self.name, id, amount
                );
                Err(BankError::AccountNotFound)
            }
            Some(account) => {
                if account.balance < amount {
                    let name = account.name.clone();
                    let balance = account.balance;
                    warn!(
                        "{:<20} bank=\"{}\" acct=\"{:<10}[{:>3}]\" bal={:>10.2} insufficient_funds amt={:>10.2}",
                        "bank::withdraw", self.name, name, id, balance, amount
                    );
                    return Err(BankError::InsufficientFunds);
                }
                let name = account.name.clone();
                let before = account.balance;
                account.balance -= amount;
                account.last_activity = SystemTime::now();
                let after = account.balance;
                info!(
                    "{:<20} bank=\"{}\" acct=\"{:<10}[{:>3}]\" bal={:>10.2}->{:>10.2} amt={:>10.2}",
                    "bank::withdraw", self.name, name, id, before, after, amount
                );
                Ok(())
            }
        }
    }

    /// Returns a snapshot of the account with the given ID, or `None` if not found.
    pub fn summary(&self, id: AccountId) -> Option<AccountSummary> {
        debug!(
            "{:<20} bank=\"{}\" id={:>4}",
            "bank::summary", self.name, id
        );
        self.find_by_id(id).map(|a| AccountSummary {
            id: a.id,
            name: a.name.clone(),
            balance: a.balance,
            last_activity: a.last_activity,
        })
    }

    /// Returns a snapshot of the account with the given name, or `None` if not found.
    ///
    /// When multiple accounts share a name, returns the first-registered one.
    pub fn summary_by_name(&self, name: &str) -> Option<AccountSummary> {
        debug!(
            "{:<20} bank=\"{}\" name=\"{}\"",
            "bank::summary_by_name", self.name, name
        );
        self.find_by_name(name).map(|a| AccountSummary {
            id: a.id,
            name: a.name.clone(),
            balance: a.balance,
            last_activity: a.last_activity,
        })
    }

    /// Returns snapshots of all accounts in insertion order.
    pub fn summaries(&self) -> Vec<AccountSummary> {
        debug!(
            "{:<20} bank=\"{}\" count={}",
            "bank::summaries", self.name, self.accounts.len()
        );
        self.accounts
            .iter()
            .map(|a| AccountSummary {
                id: a.id,
                name: a.name.clone(),
                balance: a.balance,
                last_activity: a.last_activity,
            })
            .collect()
    }

    fn find_by_id(&self, id: AccountId) -> Option<&Account> {
        let result = self.accounts.iter().find(|a| a.id == id);
        debug!(
            "{:<20} bank=\"{}\" id={:>4} found={}",
            "bank::find_by_id",
            self.name,
            id,
            result.is_some()
        );
        result
    }

    fn find_mut_by_id(&mut self, id: AccountId) -> Option<&mut Account> {
        let result = self.accounts.iter_mut().find(|a| a.id == id);
        debug!(
            "{:<20} bank=\"{}\" id={:>4} found={}",
            "bank::find_mut_by_id",
            self.name,
            id,
            result.is_some()
        );
        result
    }

    fn find_by_name(&self, name: &str) -> Option<&Account> {
        // Resolve name → ID via the index, then scan `accounts` for the matching
        // entry. Storing IDs rather than direct references avoids self-referential
        // borrows that the borrow checker cannot verify.
        let result = self
            .name_index
            .get(name)
            .and_then(|id| self.accounts.iter().find(|a| a.id == *id));
        debug!(
            "{:<20} bank=\"{}\" name=\"{}\" found={}",
            "bank::find_by_name",
            self.name,
            name,
            result.is_some()
        );
        result
    }

    #[allow(dead_code)]
    fn find_mut_by_name(&mut self, name: &str) -> Option<&mut Account> {
        let result = match self.name_index.get(name) {
            Some(id) => self.accounts.iter_mut().find(|a| a.id == *id),
            None => None,
        };
        debug!(
            "{:<20} bank=\"{}\" name=\"{}\" found={}",
            "bank::find_mut_by_name",
            self.name,
            name,
            result.is_some()
        );
        result
    }
}

impl fmt::Display for Bank {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} - {} accounts", self.name, self.accounts.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let b = Bank::new("Pete's Bank!");
        assert_eq!(b.accounts.len(), 0);
    }

    #[test]
    fn test_create_account() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account("checking", Decimal::from(100));
        let summary = b.summary(id).unwrap();
        assert_eq!(summary.balance, Decimal::from(100));
        assert_eq!(summary.name, "checking");
    }

    #[test]
    fn test_deposit() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account("checking", Decimal::from(100));
        b.deposit(id, Decimal::from(50)).unwrap();
        assert_eq!(b.summary(id).unwrap().balance, Decimal::from(150));
    }

    #[test]
    fn test_withdraw() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account("checking", Decimal::from(100));
        b.withdraw(id, Decimal::from(30)).unwrap();
        assert_eq!(b.summary(id).unwrap().balance, Decimal::from(70));
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account("checking", Decimal::from(100));
        assert!(matches!(
            b.withdraw(id, Decimal::from(200)),
            Err(BankError::InsufficientFunds)
        ));
    }

    #[test]
    fn test_account_not_found() {
        let mut b = Bank::new("Test Bank");
        let fake_id = AccountId::from(99u64);
        assert!(matches!(
            b.deposit(fake_id, Decimal::from(50)),
            Err(BankError::AccountNotFound)
        ));
    }

    #[test]
    fn test_find_by_name() {
        let mut b = Bank::new("Test Bank");
        let _ = b.create_account("checking", Decimal::from(100));
        let acct = b.find_by_name("checking").unwrap();
        assert_eq!(acct.balance, Decimal::from(100));
    }

    #[test]
    fn test_find_by_name_duplicate_keeps_first() {
        let mut b = Bank::new("Test Bank");
        let first_id = b.create_account("checking", Decimal::from(100));
        let _second_id = b.create_account("checking", Decimal::from(200));
        let acct = b.find_by_name("checking").unwrap();
        assert_eq!(acct.id, first_id);
        assert_eq!(acct.balance, Decimal::from(100));
    }

    #[test]
    fn test_summary_by_name() {
        let mut b = Bank::new("Test Bank");
        let _ = b.create_account("savings", Decimal::from(500));
        let summary = b.summary_by_name("savings").unwrap();
        assert_eq!(summary.balance, Decimal::from(500));
        assert_eq!(summary.name, "savings");
    }

    #[test]
    fn test_from_accounts() {
        let id1 = AccountId::from(1u64);
        let id3 = AccountId::from(3u64);
        let b = Bank::from_accounts(
            "Test Bank",
            vec![
                (id1, "checking".to_string(), Decimal::from(100)),
                (id3, "savings".to_string(), Decimal::from(300)),
            ],
        );
        assert_eq!(b.accounts.len(), 2);
        assert_eq!(b.summary(id1).unwrap().balance, Decimal::from(100));
        assert_eq!(b.summary(id3).unwrap().balance, Decimal::from(300));
        assert_eq!(b.next_id, 4);
    }
}
