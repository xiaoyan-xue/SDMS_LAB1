// This file will be replaced by the runner

#[cfg(test)]
mod basic {
    use crate::Value;
    use crate::operator::sort::sort_impl::*;
    use crate::operator::{DummyScan, Operator, Record};
    use std::cmp::Ordering;

    #[test]
    fn basic_test() -> Result<(), Box<dyn std::error::Error>> {
        let number_of_records = 100usize;
        const COLUMN: usize = 1;
        let mut records = Vec::new();
        for i in 0..number_of_records {
            records.push(Record::new(vec![
                Value::Int(i as i32),
                Value::Int(i as i32 % 10),
                Value::Varchar(format!("test {i}")),
            ]))
        }
        let child = Box::new(DummyScan::new(records.clone()));

        let cmp = |r1: &Record, r2: &Record| -> Ordering {
            r1.get(COLUMN).unwrap().cmp(r2.get(COLUMN).unwrap())
        };

        let mut sort_op = Sort::new(child, cmp);

        sort_op.open();

        let mut result = Vec::new();

        while let Some(record) = sort_op.next() {
            result.push(record);
        }

        sort_op.close();

        let mut current_min = Value::Int(i32::MIN);

        assert_eq!(result.len(), number_of_records);

        for rec in result {
            //println!("{:?}", rec);
            let value = rec.get(COLUMN).unwrap();
            assert!(current_min <= *value);
            current_min = (*value).clone();
        }

        Ok(())
    }
}
