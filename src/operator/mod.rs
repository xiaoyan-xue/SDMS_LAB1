// This file will be replaced by the runner

use std::collections::HashMap;
use std::fmt::Debug;

use crate::{BasePage, PageID, Value};

/// Volcano operator trait. All operators must implement this trait.
pub trait Operator {
    /// Initialize child operators (call open on them) and then initialize this operator.
    fn open(&mut self);
    /// Get the next record. Returns [None] if the end of the data stream is reached.
    fn next(&mut self) -> Option<Record>;
    /// Cleans up children (call close on them) and then clean up this operator.
    fn close(&mut self);
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Record {
    record: Vec<Value>,
}

impl Record {
    pub fn new(values: Vec<Value>) -> Self {
        Record { record: values }
    }

    pub fn len(&self) -> usize {
        self.record.len()
    }

    pub fn is_empty(&self) -> bool {
        self.record.is_empty()
    }

    pub fn get(&self, idx: usize) -> Option<&Value> {
        self.record.get(idx)
    }

    pub fn get_mut(&mut self, idx: usize) -> Option<&mut Value> {
        self.record.get_mut(idx)
    }
}

impl From<Vec<Value>> for Record {
    fn from(value: Vec<Value>) -> Self {
        Record { record: value }
    }
}

impl From<Record> for Vec<Value> {
    fn from(value: Record) -> Self {
        value.record
    }
}

pub trait Table {
    fn page_list(&self) -> &[PageID];
}

type DummyPage = BasePage<Record, (), 256>;

impl DummyPage {
    pub fn new_from_vec(id: PageID, records: Vec<Record>) -> Self {
        let mut result = DummyPage::default();

        result.id = id;
        result.length = records.len();
        for (i, record) in records.into_iter().enumerate() {
            result.update(record, i).unwrap();
        }
        result
    }
    pub fn get_records(&self) -> Vec<Record> {
        let mut vec = vec![];
        for i in 0..self.len() {
            match self.read(i) {
                Some(record) => vec.push(record.clone()),
                None => panic!("Shouldnt happen"),
            }
        }
        vec
    }
}

impl Default for DummyPage {
    fn default() -> Self {
        let records: [Record; Self::CAPACITY] = std::array::from_fn(|_| Record::new(vec![]));
        DummyPage::new(PageID(0), records, 0, ())
    }
}

pub trait BufferPool {
    fn pin(&mut self, id: PageID) -> Box<DummyPage>;
    fn unpin(&mut self, page: Box<DummyPage>);
}

pub struct DummyScan {
    i: usize,
    vec: Vec<Record>,
}

impl DummyScan {
    pub fn new(vec: Vec<Record>) -> Self {
        DummyScan { i: 0, vec }
    }
}

impl Operator for DummyScan {
    fn open(&mut self) {
        self.i = 0;
    }

    fn next(&mut self) -> Option<Record> {
        let ret = self.vec.get(self.i).cloned();
        self.i += 1;
        ret
    }

    fn close(&mut self) {}
}

#[derive(Debug, Clone)]
pub struct DummyTable {
    vec: Vec<PageID>,
}

impl DummyTable {
    pub fn new(vec: Vec<PageID>) -> Self {
        DummyTable { vec }
    }
}
impl Table for DummyTable {
    fn page_list(&self) -> &[PageID] {
        self.vec.as_slice()
    }
}

#[derive(Debug, Clone)]
pub struct DummyBufferPool {
    pages: HashMap<PageID, DummyPage>,
    empty_page: DummyPage,
    pub pin_map: HashMap<PageID, usize>,
}

impl DummyBufferPool {
    pub fn new(
        pages: HashMap<PageID, DummyPage>,
        empty_page: DummyPage,
        pin_map: HashMap<PageID, usize>,
    ) -> Self {
        Self {
            pages,
            empty_page,
            pin_map,
        }
    }
}

impl BufferPool for DummyBufferPool {
    fn pin(&mut self, id: PageID) -> Box<DummyPage> {
        match self.pin_map.get_mut(&id) {
            Some(p) => *p += 1,
            None => {
                self.pin_map.insert(id, 1);
            }
        };

        match self.pages.get(&id) {
            Some(p) => Box::new(p.clone()),
            None => Box::new(self.empty_page.clone()),
        }
    }

    fn unpin(&mut self, page: Box<DummyPage>) {
        match self.pin_map.get_mut(&page.id()) {
            Some(p) => *p = (*p).checked_sub(1).unwrap(),
            None => {
                self.pin_map.insert(page.id(), 1);
            }
        };
    }
}

pub mod join;
pub mod sort;
pub mod table_scan;
