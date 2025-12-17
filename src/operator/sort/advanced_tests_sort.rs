// This file will be replaced by the runner

#[cfg(test)]
mod advanced {
    use crate::operator::sort::sort_impl::*;

    /// Make sure that the operator panics if open is not called before next is called
    #[test]
    #[should_panic]
    fn test_init() {
        unimplemented!();
    }

    /// Test the Sort operator with random values on an Int column
    /// Make sure all Records are returned in the correct order
    #[test]
    fn test_sort_integer() -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!();
    }

    /// Test Sort with random values on a varchar column in reverse order.
    /// Make sure all Records are returned in the correct order
    #[test]
    fn test_sort_varchar() -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!();
    }
}
