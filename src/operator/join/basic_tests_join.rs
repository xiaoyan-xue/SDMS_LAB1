// This file will be replaced by the runner

#[cfg(test)]
mod basic {
    use crate::Value;
    use crate::operator::join::join_impl::*;
    use crate::operator::{DummyScan, Operator, Record};

    #[test]
    fn basic_test() -> Result<(), Box<dyn std::error::Error>> {
        let number_of_records = 100usize;
        let mut records = Vec::new();
        let mut expected_results = Vec::new();

        for i in 0..number_of_records {
            let rec = Record::new(vec![
                Value::Int(i as i32),
                Value::Int(i as i32),
                Value::Varchar(format!("test {i}")),
            ]);
            let mut rec_vec: Vec<Value> = rec.clone().into();
            rec_vec.append(&mut rec_vec.clone());
            expected_results.push(Record::new(rec_vec));
            records.push(rec.clone());
        }

        let child_left = Box::new(DummyScan::new(records.clone()));

        let child_right = Box::new(DummyScan::new(records.clone()));

        let mut hash_op = EquiHashJoin::new(child_left, child_right, 0, 1);

        hash_op.open();

        let mut result = Vec::new();

        while let Some(record) = hash_op.next() {
            result.push(record);
        }

        hash_op.close();

        assert_eq!(result.len(), number_of_records);

        for rec in result {
            //println!("{:?}", rec);
            assert!(expected_results.contains(&rec));
        }
        Ok(())
    }
}
