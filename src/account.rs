use crate::account_id::AccountId;
use std::fmt;

#[derive(Clone)]
pub struct Account {
    pub id: AccountId,
    pub balance: f64,
}

impl Account {
    pub fn new(id: AccountId, balance: f64) -> Self {
        Self { id, balance }
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\tAccount({}): balance = {}", &self.id, &self.balance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let acct = Account::new(45.into(), 0.0);
        assert_eq!(acct.balance, 0.0f64);
    }

    #[test]
    fn test_new_nonempty() {
        let acct = Account::new(45.into(), 100.0);
        assert_eq!(acct.balance, 100.0);
    }
}
