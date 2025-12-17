use std::{cell::RefCell, rc::Rc};

use crate::operator::{BufferPool, Operator, Record, Table};

/// A TableScan that returns all records of all pages of the respective table.
/// Has access to a BufferPool to get data pages.
pub struct TableScan {
    table: Rc<dyn Table>,
    buffer: Rc<RefCell<dyn BufferPool>>,
}

impl TableScan {
    pub fn new(table: Rc<dyn Table>, buffer: Rc<RefCell<dyn BufferPool>>) -> Self {
        todo!()
    }
}

impl Operator for TableScan {
    fn open(&mut self) {
        todo!()
    }

    /// Emit the next record in this table, taken from the tables' pages.
    /// When all records have been emitted, emit None.
    fn next(&mut self) -> Option<Record> {
        todo!()
    }

    fn close(&mut self) {
        todo!()
    }
}
