use crate::operator::{Operator, Record};
use std::cmp::Ordering;

/// An operator that emits its input in sorted order.
/// "cmp" is a compare function that defines the sort order.
pub struct Sort {
    child: Box<dyn Operator>,
    cmp: fn(&Record, &Record) -> Ordering,
}

impl Sort {
    pub fn new(child: Box<dyn Operator>, cmp: fn(&Record, &Record) -> Ordering) -> Self {
        todo!()
    }
}

impl Operator for Sort {
    /// Open the child operator and sort its output into an intermediate data structure.
    fn open(&mut self) {
        todo!()
    }

    /// Return the child output in sorted order, or None when done.
    fn next(&mut self) -> Option<Record> {
        todo!()
    }

    fn close(&mut self) {
        todo!()
    }
}
