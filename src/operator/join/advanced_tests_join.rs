// This file will be replaced by the runner

#[cfg(test)]
mod advanced {
    use crate::operator::join::join_impl::*;

    /// Make sure that the operator panics if open is not called before next is called
    #[test]
    #[should_panic]
    fn test_init() {
        unimplemented!();
    }

    /// Some entries have no join partner
    #[test]
    fn hash_join_no_join_partner() -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!();
    }

    /// Some entries have no join partners. Some have many. Left child layout is different from
    /// right child column layout
    #[test]
    fn hash_join_many_join_partners() -> Result<(), Box<dyn std::error::Error>> {
        unimplemented!();
    }
}
