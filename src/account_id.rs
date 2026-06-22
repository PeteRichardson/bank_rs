use std::fmt::Display;
use std::ops::Add;

/// Opaque identifier for a bank account.
///
/// A newtype over `u64` that prevents accidental mixing of raw integers and
/// account IDs at function-call boundaries.
#[derive(Debug, PartialEq, Eq, Copy, Clone, PartialOrd, Ord)]
pub struct AccountId {
    id: u64,
}

impl Display for AccountId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.id)
    }
}


impl Add<u64> for AccountId {
    type Output = AccountId;

    fn add(self, other: u64) -> AccountId {
        AccountId {
            id: self.id + other,
        }
    }
}

impl From<u64> for AccountId {
    fn from(id: u64) -> Self {
        AccountId { id }
    }
}

impl From<AccountId> for u64 {
    fn from(id: AccountId) -> u64 {
        id.id
    }
}
