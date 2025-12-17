// This file will be replaced by the runner

#[cfg(test)]
mod advanced {
    use crate::index::*;

    /// Tests inserting and looking up a medium amount of records in descending order.
    #[test]
    fn reverse_insert() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Tests inserting and looking up a medium amount of records in random order and with random RecordIDs
    #[test]
    fn random_insert_random_rid() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Tests the exact number of allocated pages after inserting a large number of records.
    #[test]
    fn tree_size() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Tests the insertion and lookup of a large number of increasing keys with their records.
    #[test]
    fn insert_lookup_large() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a large number of random key/value pairs and then tests lookup of them.
    /// Keys are from the whole possible key range
    #[test]
    fn test_random_insert_lookup() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a large number of random key/value pairs and then tests lookup of them. Limits the
    /// key range so that overwrites are frequent.
    #[test]
    fn test_random_insert_update_lookup() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts extreme values from the possible key range and random values and tests if lookup
    /// works.
    #[test]
    fn test_extreme_values() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a large number of keys, then tests lookup of a large number of non-existent (not inserted) keys.
    #[test]
    fn test_nonexistent() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a small number of keys and then searches for an empty range
    #[test]
    fn empty_range_scan() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a small number of keys and then searches for a range with exactly one contained key
    #[test]
    fn single_res_range_scan() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a medium number of keys and then searches for a range that spans multiple leaves
    #[test]
    fn range_scan_multi_node() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a medium number of keys in random order and then searches for a range that spans multiple leaves
    #[test]
    fn random_insert_range() -> Result<(), DatabaseError> {
        unimplemented!();
    }

    /// Inserts a medium number of keys in random order and then searches for a range that contains all inserted keys
    #[test]
    fn random_full_range() -> Result<(), DatabaseError> {
        unimplemented!();
    }
}
