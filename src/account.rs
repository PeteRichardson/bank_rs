use crate::account_id::AccountId;
use rust_decimal::Decimal;
use std::fmt;
use std::time::SystemTime;

/// Internal account state; never exposed directly outside the crate.
///
/// All external reads go through [`Bank::summary`] / [`Bank::summaries`],
/// which project this into [`crate::bank::AccountSummary`].
#[derive(Debug, Clone)]
pub(crate) struct Account {
    pub(crate) id: AccountId,
    pub(crate) name: String,
    pub(crate) balance: Decimal,
    pub(crate) last_activity: SystemTime,
}

impl Account {
    /// Creates a new account with `last_activity` set to the current wall-clock time.
    pub(crate) fn new(id: AccountId, name: String, balance: Decimal) -> Self {
        Self {
            id,
            name,
            balance,
            last_activity: SystemTime::now(),
        }
    }
}

impl fmt::Display for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "\tAccount({}): balance = ${:.2}", self.id, self.balance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_empty() {
        let acct = Account::new(45.into(), "test".to_string(), Decimal::ZERO);
        assert_eq!(acct.balance, Decimal::ZERO);
    }

    #[test]
    fn test_new_nonempty() {
        let acct = Account::new(45.into(), "test".to_string(), Decimal::from(100));
        assert_eq!(acct.balance, Decimal::from(100));
    }
}
