// This file will be replaced by the runner

//! # Scalable Datamanagement Systems - Lab 1

pub mod index;
pub mod kwaymerge;
pub mod operator;

use std::fmt::{Debug, Display};

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Ord, Default)]
pub struct PageID(u32);

impl Display for PageID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u32> for PageID {
    fn from(value: u32) -> Self {
        PageID(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Ord, Default)]
pub struct SlotID(u16);

impl Display for SlotID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u16> for SlotID {
    fn from(value: u16) -> Self {
        SlotID(value)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Hash, Ord, Default)]
pub struct RecordID {
    pub page_id: PageID,
    pub slot_id: SlotID,
}

impl RecordID {
    pub fn new(page_id: PageID, slot_id: SlotID) -> Self {
        RecordID { page_id, slot_id }
    }
}

impl Display for RecordID {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "RecordID({},{})", self.page_id.0, self.slot_id.0)
    }
}

#[derive(Error, Debug, PartialEq)]
pub enum DatabaseError {
    #[error("buffer pool ran out of free frames!")]
    AllPagesPinned,
    #[error("invalid page ID: {0}!")]
    InvalidPageID(PageID),
    #[error("invalid slot ID: {0}!")]
    InvalidSlotID(SlotID),
    #[error("page {0} is currently in use by another task")]
    PageInUse(PageID),
    #[error("type mismatch")]
    TypeMismatch(Value),
    #[error("Page is already full!")]
    PageFull,
    #[error("an unknown error occurred!")]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Varchar(String),
    PageID(PageID),
    SlotID(SlotID),
    RecordID(RecordID),
}

impl TryInto<bool> for Value {
    type Error = DatabaseError;

    fn try_into(self) -> Result<bool, Self::Error> {
        match self {
            Value::Bool(b) => Ok(b),
            _ => Err(DatabaseError::TypeMismatch(self)),
        }
    }
}

impl TryInto<i32> for Value {
    type Error = DatabaseError;

    fn try_into(self) -> Result<i32, Self::Error> {
        match self {
            Value::Int(i) => Ok(i),
            _ => Err(DatabaseError::TypeMismatch(self)),
        }
    }
}

impl TryInto<PageID> for Value {
    type Error = DatabaseError;

    fn try_into(self) -> Result<PageID, Self::Error> {
        match self {
            Value::PageID(pid) => Ok(pid),
            _ => Err(DatabaseError::TypeMismatch(self)),
        }
    }
}

impl TryInto<SlotID> for Value {
    type Error = DatabaseError;

    fn try_into(self) -> Result<SlotID, Self::Error> {
        match self {
            Value::SlotID(sid) => Ok(sid),
            _ => Err(DatabaseError::TypeMismatch(self)),
        }
    }
}

impl TryInto<RecordID> for Value {
    type Error = DatabaseError;

    fn try_into(self) -> Result<RecordID, Self::Error> {
        match self {
            Value::RecordID(rid) => Ok(rid),
            _ => Err(DatabaseError::TypeMismatch(self)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BasePage<RT, HT, const CAP: usize> {
    pub id: PageID,
    records: [RT; CAP],
    pub length: usize,
    pub header: HT,
}

impl<RT, HT, const CAP: usize> BasePage<RT, HT, CAP> {
    /// You may change this for local testing, but it must be 256 for testing in GitLab
    pub const CAPACITY: usize = CAP;

    pub fn new(id: PageID, records: [RT; CAP], length: usize, header: HT) -> Self {
        Self {
            id,
            records,
            length,
            header,
        }
    }

    fn id(&self) -> PageID {
        self.id
    }

    fn len(&self) -> usize {
        self.length
    }

    fn read(&self, slot: usize) -> Option<&RT> {
        if slot >= self.len() {
            None
        } else {
            Some(&self.records[slot])
        }
    }

    /// We suggest to make use of this helper function
    fn update(&mut self, record: RT, slot: usize) -> Result<(), DatabaseError> {
        if slot >= Self::CAPACITY {
            return Err(DatabaseError::InvalidSlotID(SlotID(slot as u16)));
        }

        self.records[slot] = record;
        Ok(())
    }
}
