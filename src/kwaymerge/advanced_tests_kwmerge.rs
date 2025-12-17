// This file will be replaced by the runner Still you can add tests here for local testing

#[cfg(test)]
mod advanced_tests {
    use crate::kwaymerge::{KwayPage, kwmerge};
    // You can use the helper functions defined in the basic tests module
    use crate::kwaymerge::basic_tests_kwmerge::*;
    use crate::{PageID, RecordID, SlotID};

    // ======================================== TEST MERGE ============================================

    /// Merges k sorted lists of pages, where each page can be partially filled
    /// (i.e., page.len()<=KwayPage::CAPACITY).
    /// Checks that no more pages than necessary are used to hold the result.
    /// Example:
    /// KwayPage::CAPACITY = 10 (records per page)
    /// Input pages:
    ///     1) [1 3 5 7 9 0 0 0 0 0] page.len() = 5 (0s are padding)
    ///     2) [2 4 6 8 10 0 0 0 0 0] page.len() = 5 (0s are padding)
    ///     Sorted output can fit in a single page -> required pages = 1
    /// Output pages:
    ///     1) [1 2 3 4 5 6 7 8 9 10] page.len() = 10
    ///     2) [0 0 0 0 0 0 0 0 0 0] page.len() = 0
    ///     -> Since the second page has length 0, the number of used pages is considered to be 1.
    ///
    /// Remember that the Vector of input pages and output pages contain the same number of
    /// elements.
    /// A page is considered empty if its 'length' attribute is equal to zero.
    #[test]
    fn unused_pages_in_merge() {
        unimplemented!();
    }

    /// Merges k sorted lists of pages, where each page is completely filled
    /// (i.e., page.len() == KwayPage::CAPACITY).
    /// Checks that the vector or RecordIDs returned from the 'merge' function matches
    /// the result of the reference implementation.
    /// To correctly pass this test, check that:
    ///     1) In case two or more pages share the same minimum value at a given merging step, the
    ///        first of such pages is selected as the one containing the minimum.
    ///     2) The vector of RecordIDs is filled with the PageID + SlotID of every page that is
    ///        currently being merged every time one of the output pages reaches maximum
    ///        capacity and needs to be swapped out. The SlotID of the page that contains the
    ///        minimum value when the output page becomes full must be increased AFTER the current
    ///        state is inserted in the output RecordIDs vector.
    ///
    /// Example: 3-way merge of the following pages
    /// 1) PageID 0: [2 7 8 9]
    ///                 ^
    /// 2) PageID 3: [0 6 7 10]
    ///                 ^
    /// 3) PageID 6: [1 5 8 12]
    ///                   ^
    /// The current states are:
    /// (PageID 0, SlotID 1)
    /// (PageID 3, SlotID 1)
    /// (PageID 6, SlotID 2)
    ///
    /// Adding the value 6 from PageID 3 to the output page resulted
    /// in outpage.len() == KwayPage::CAPACITY.
    /// Thus, the output page needs to be swapped for a new one.
    /// The state to be inserted in this case is the one reported above.
    /// After that, the SlotID of PageID 3 can be increased by 1.
    #[test]
    fn merge_full_pages_state_at_finalization() {
        unimplemented!();
    }

    /// Merges k sorted lists of pages, where each page can be partially filled.
    /// (i.e., page.len() <= KwayPage::CAPACITY).
    /// Checks that the vector or RecordIDs returned from the 'merge' function matches
    /// the result of the reference implementation.
    /// (same as 'merge_full_pages_state_at_finalization' test).
    #[test]
    fn merge_incomplete_pages_state_at_finalization() {
        unimplemented!();
    }

    // ======================================== TEST SORT ============================================

    /// Sorts n partially-filled pages (i.e., page.len()<=KwaPage::CAPACITY).
    /// Checks that no more pages than necessary are used to hold the result.
    /// Similar to 'unused_pages_in_merge', but tests the full sort.
    #[test]
    fn unused_pages_in_sort() {
        unimplemented!();
    }
}
