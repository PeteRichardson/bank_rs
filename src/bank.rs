use crate::account::Account;
use crate::account_id::AccountId;
use log::{debug, info, warn};
use rust_decimal::Decimal;
use std::fmt;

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

pub struct AccountSummary {
    pub id: AccountId,
    pub balance: Decimal,
}

impl fmt::Display for AccountSummary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\tAccount({}): balance = ${:.2}", self.id, self.balance)
    }
}

pub struct Bank {
    pub name: String,
    accounts: Vec<Account>,
    next_id: u64,
}

impl Bank {
    pub fn new(name: &str) -> Self {
        info!("{:<20} bank=\"{}\"", "bank::new", name);
        Self {
            name: name.to_string(),
            accounts: vec![],
            next_id: 1,
        }
    }

    pub fn from_accounts(name: &str, accounts: Vec<(AccountId, Decimal)>) -> Self {
        let next_id = accounts
            .iter()
            .map(|(id, _)| u64::from(*id))
            .max()
            .unwrap_or(0)
            + 1;
        info!("{:<20} bank=\"{}\" count={} next_id={}", "bank::from_accounts", name, accounts.len(), next_id);
        for (id, bal) in &accounts {
            info!("{:<20} bank=\"{}\" id={:>4} balance={:>10.2}", "bank::from_accounts", name, id, bal);
        }
        Self {
            name: name.to_string(),
            accounts: accounts
                .into_iter()
                .map(|(id, bal)| Account::new(id, bal))
                .collect(),
            next_id,
        }
    }

    pub fn create_account(&mut self, balance: Decimal) -> AccountId {
        let id = AccountId::from(self.next_id);
        self.next_id += 1;
        self.accounts.push(Account::new(id, balance));
        info!("{:<20} bank=\"{}\" id={:>4} balance={:>10.2}->{:>10.2}", "bank::create_account", self.name, id, Decimal::ZERO, balance);
        id
    }

    pub fn deposit(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError> {
        match self.find_mut(id) {
            None => {
                warn!("{:<20} bank=\"{}\" id={:>4} account_not_found         amount={:>10.2}", "bank::deposit", self.name, id, amount);
                Err(BankError::AccountNotFound)
            }
            Some(account) => {
                let before = account.balance;
                account.balance += amount;
                let after = account.balance;
                info!("{:<20} bank=\"{}\" id={:>4} balance={:>10.2}->{:>10.2} amount={:>10.2}", "bank::deposit", self.name, id, before, after, amount);
                Ok(())
            }
        }
    }

    pub fn withdraw(&mut self, id: AccountId, amount: Decimal) -> Result<(), BankError> {
        match self.find_mut(id) {
            None => {
                warn!("{:<20} bank=\"{}\" id={:>4} account_not_found         amount={:>10.2}", "bank::withdraw", self.name, id, amount);
                Err(BankError::AccountNotFound)
            }
            Some(account) => {
                if account.balance < amount {
                    let balance = account.balance;
                    warn!("{:<20} bank=\"{}\" id={:>4} balance={:>10.2} insufficient_funds amount={:>10.2}", "bank::withdraw", self.name, id, balance, amount);
                    return Err(BankError::InsufficientFunds);
                }
                let before = account.balance;
                account.balance -= amount;
                let after = account.balance;
                info!("{:<20} bank=\"{}\" id={:>4} balance={:>10.2}->{:>10.2} amount={:>10.2}", "bank::withdraw", self.name, id, before, after, amount);
                Ok(())
            }
        }
    }

    pub fn summary(&self, id: AccountId) -> Option<AccountSummary> {
        debug!("{:<20} bank=\"{}\" id={:>4}", "bank::summary", self.name, id);
        self.find(id).map(|a| AccountSummary {
            id: a.id,
            balance: a.balance,
        })
    }

    pub fn summaries(&self) -> Vec<AccountSummary> {
        debug!("{:<20} bank=\"{}\" count={}", "bank::summaries", self.name, self.accounts.len());
        self.accounts
            .iter()
            .map(|a| AccountSummary {
                id: a.id,
                balance: a.balance,
            })
            .collect()
    }

    fn find(&self, id: AccountId) -> Option<&Account> {
        let result = self.accounts.iter().find(|a| a.id == id);
        debug!("{:<20} bank=\"{}\" id={:>4} found={}", "bank::find", self.name, id, result.is_some());
        result
    }

    fn find_mut(&mut self, id: AccountId) -> Option<&mut Account> {
        let result = self.accounts.iter_mut().find(|a| a.id == id);
        debug!("{:<20} bank=\"{}\" id={:>4} found={}", "bank::find_mut", self.name, id, result.is_some());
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
        let id = b.create_account(Decimal::from(100));
        let summary = b.summary(id).unwrap();
        assert_eq!(summary.balance, Decimal::from(100));
    }

    #[test]
    fn test_deposit() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account(Decimal::from(100));
        b.deposit(id, Decimal::from(50)).unwrap();
        assert_eq!(b.summary(id).unwrap().balance, Decimal::from(150));
    }

    #[test]
    fn test_withdraw() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account(Decimal::from(100));
        b.withdraw(id, Decimal::from(30)).unwrap();
        assert_eq!(b.summary(id).unwrap().balance, Decimal::from(70));
    }

    #[test]
    fn test_withdraw_insufficient_funds() {
        let mut b = Bank::new("Test Bank");
        let id = b.create_account(Decimal::from(100));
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
    fn test_from_accounts() {
        let id1 = AccountId::from(1u64);
        let id3 = AccountId::from(3u64);
        let b = Bank::from_accounts(
            "Test Bank",
            vec![(id1, Decimal::from(100)), (id3, Decimal::from(300))],
        );
        assert_eq!(b.accounts.len(), 2);
        assert_eq!(b.summary(id1).unwrap().balance, Decimal::from(100));
        assert_eq!(b.summary(id3).unwrap().balance, Decimal::from(300));
        assert_eq!(b.next_id, 4);
    }
}
