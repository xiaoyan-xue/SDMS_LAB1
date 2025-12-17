use crate::Value;
use crate::operator::{Operator, Record};

/// An equi-hash-join for equality joins of two tables.
/// The left child is guaranteed to only contain unique join keys, and the hash-table
/// should always be created using this side (left = build side).
pub struct EquiHashJoin {
    left_child: Box<dyn Operator>,
    /// The column index of the join key in the left child output.
    left_join_key: usize,
    right_child: Box<dyn Operator>,
    /// The column index of the join key in the right child output.
    right_join_key: usize,
    // Add additional fields here if needed.
}

impl EquiHashJoin {
    pub fn new(
        left_child: Box<dyn Operator>,
        right_child: Box<dyn Operator>,
        left_join_key: usize,
        right_join_key: usize,
    ) -> Self {
        todo!()
    }
}

impl Operator for EquiHashJoin {
    /// Open the child operators and build the hash table.
    fn open(&mut self) {
        todo!()
    }

    /// Emit the next joined tuple or None if there are no more join partners.
    /// A joined tuple is a record of the concatenated values of the two joined rows (left, then right values).
    fn next(&mut self) -> Option<Record> {
        todo!()
    }

    fn close(&mut self) {
        todo!()
    }
}
