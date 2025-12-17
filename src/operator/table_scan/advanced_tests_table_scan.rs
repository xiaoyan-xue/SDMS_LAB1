// This file will be replaced by the runner

#[cfg(test)]
mod advanced {
    use crate::operator::table_scan::table_scan_impl::*;
    use std::{cell::RefCell, rc::Rc};

    /// Make sure that the operator panics if open is not called before next is called
    #[test]
    #[should_panic]
    fn test_init() {
        unimplemented!();
    }

    /// Test the TableScan with multiple pages and make sure pages are unpinned after use
    #[test]
    fn test_table_scan_multiple_pages() -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!();
    }
}
