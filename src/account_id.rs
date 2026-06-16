use std::cmp::Ordering;
use std::fmt::Display;
use std::ops::Add;

#[derive(Debug, PartialEq, Eq, Copy, Clone, PartialOrd)]
pub struct AccountId {
    id: u64,
}

impl Display for AccountId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.id)
    }
}

impl PartialOrd<u64> for AccountId {
    fn partial_cmp(&self, other: &u64) -> Option<Ordering> {
        self.id.partial_cmp(other)
    }
}

impl PartialEq<u64> for AccountId {
    fn eq(&self, other: &u64) -> bool {
        self.id == *other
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
