use std::cmp::Ordering;
use std::fmt::Display;
use std::ops::Add;

#[derive(Debug, PartialEq, Eq, Copy, Clone, PartialOrd)]
pub struct AccountId {
    id: u32,
}

impl Display for AccountId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> Result<(), std::fmt::Error> {
        write!(f, "{}", self.id)
    }
}

impl PartialOrd<u32> for AccountId {
    fn partial_cmp(&self, other: &u32) -> Option<Ordering> {
        self.id.partial_cmp(other)
    }
}

impl PartialEq<u32> for AccountId {
    fn eq(&self, other: &u32) -> bool {
        self.id == *other
    }
}

impl Add<u32> for AccountId {
    type Output = AccountId;

    fn add(self, other: u32) -> AccountId {
        AccountId {
            id: self.id + other,
        }
    }
}

impl From<u32> for AccountId {
    fn from(id: u32) -> Self {
        AccountId { id }
    }
}

impl From<AccountId> for u32 {
    fn from(id: AccountId) -> u32 {
        id.id
    }
}
