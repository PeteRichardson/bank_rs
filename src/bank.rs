use crate::account::Account;
use crate::account_id::AccountId;
use rust_decimal::Decimal;
use std::fmt::Display;

pub struct Bank {
    pub name: String,
    pub accounts: Vec<Account>,
}

impl Bank {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            accounts: vec![],
        }
    }
    fn unique_account_id(&self) -> AccountId {
        let mut id = 0;
        for account in &self.accounts {
            if account.id > id {
                id = account.id.into();
            }
        }
        AccountId::from(id + 1)
    }
    pub fn create_account(&mut self, balance: Decimal) -> Account {
        let id = self.unique_account_id();
        let account = Account::new(id, balance);
        self.accounts.push(account.clone());
        account
    }
    pub fn add_account(&mut self, account: Account) {
        self.accounts.push(account);
    }
}

impl Display for Bank {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(f, "{} - {} accounts", self.name, self.accounts.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let b = Bank::new("Pete's Bank!");
        assert_eq!(b.accounts.len(), 0)
    }

    #[test]
    fn test_add_account() {
        let mut b = Bank::new("NewAccount Bank!");
        let a = Account::new(23.into(), Decimal::from(100));
        b.add_account(a);
        assert_eq!(b.accounts.len(), 1)
    }

    #[test]
    fn test_create_account() {
        let initial_balance = Decimal::from(66);
        let mut b = Bank::new("CreateAccount Bank");
        b.create_account(initial_balance);
        assert_eq!(b.accounts.len(), 1);
        assert_eq!(b.accounts[0].balance, initial_balance)
    }
}
