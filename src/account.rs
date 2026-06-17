use crate::account_id::AccountId;
use rust_decimal::Decimal;
use std::fmt;

#[derive(Clone)]
pub(crate) struct Account {
    pub(crate) id: AccountId,
    pub(crate) balance: Decimal,
}

impl Account {
    pub(crate) fn new(id: AccountId, balance: Decimal) -> Self {
        Self { id, balance }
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
        let acct = Account::new(45.into(), Decimal::ZERO);
        assert_eq!(acct.balance, Decimal::ZERO);
    }

    #[test]
    fn test_new_nonempty() {
        let acct = Account::new(45.into(), Decimal::from(100));
        assert_eq!(acct.balance, Decimal::from(100));
    }
}
