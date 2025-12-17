// This file will be replaced by the runner

#[cfg(test)]
mod basic {
    use crate::operator::table_scan::table_scan_impl::*;
    use crate::operator::{DummyBufferPool, DummyPage, DummyTable, Operator, Record};
    use crate::{PageID, Value};
    use std::collections::HashMap;
    use std::{cell::RefCell, rc::Rc};

    #[test]
    fn basic_test() -> Result<(), Box<dyn std::error::Error>> {
        let mut dummy_table_page_vector = Vec::new();
        dummy_table_page_vector.push(PageID(0));

        let mut dummy_page_vector = Vec::new();

        let mut records = Vec::new();

        records.push(Record::new(vec![Value::Int(1), Value::Int(2)]));

        dummy_page_vector.push(DummyPage::new_from_vec(PageID(0), records));

        let mut page_pool = HashMap::new();

        for p in &dummy_page_vector {
            page_pool
                .insert(p.id(), p.clone())
                .ok_or(())
                .expect_err("page id to be unique");
        }

        let empty_page = DummyPage::default();

        let buffer_pool = DummyBufferPool::new(page_pool, empty_page, HashMap::new());

        let table = DummyTable::new(dummy_table_page_vector);

        let table = Rc::new(table);
        let buffer = Rc::new(RefCell::new(buffer_pool));

        let mut table_scan = TableScan::new(table, buffer.clone());

        table_scan.open();

        let expected = Record::new(vec![Value::Int(1), Value::Int(2)]);

        if let Some(record) = table_scan.next() {
            assert_eq!(record, expected);
        } else {
            panic!("expected next to return a value");
        }

        table_scan.close();

        Ok(())
    }
}
