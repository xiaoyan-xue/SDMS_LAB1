// This file will be replaced by the runner

use crate::*;

/// A record in a B+Tree. The key is an i32 and the value is of type ValueType.
/// For inner nodes, ValueType is PageID. For leaf nodes, ValueType is RecordID.
#[derive(Debug, Clone, Copy)]
pub struct BTreeRecord<ValueType> {
    key: i32,
    value: ValueType,
}

/// The header of a leaf page. It contains a pointer to the left sibling and a pointer to the right
/// sibling.
#[derive(Debug, Clone)]
pub struct BTreeHeader {
    left: Option<PageID>,
    right: Option<PageID>,
}

/// A B+Tree with unique keys. Since the buffer manager that contains the pages is an independent
/// data structure passed to the btree methods, the btree itself only needs the root page ID as
/// state.
pub struct UniqueBPlusTree {
    root_page: PageID,
}

/// A generic B+Tree page. The generic parameters ValueType and HeaderType are the value type of
/// the records in the page and the header type of the page. CAP is the capacity of the page.
/// This type is useful to write functions that work on both page types.
pub type GenericBTreePage<ValueType, HeaderType, const CAP: usize> =
    BasePage<BTreeRecord<ValueType>, HeaderType, CAP>;
/// Type of inner B+Tree pages. The default capacity is 508 (= 508 children and 507 keys). This can
/// be reduced to even numbers larger or equal to 4 for local testing purposes. In the testing
/// pipeline, tests and benchmarks will always be run with the default size.
pub type InnerPage = GenericBTreePage<PageID, (), 508>;
/// Type of leaf B+Tree pages. The default capacity is 336 (= 336 RecordIDs and 336 keys). This can
/// be reduced to even numbers larger or equal to 4 for local testing purposes. In the testing
/// pipeline, tests and benchmarks will always be run with the default size.
pub type LeafPage = GenericBTreePage<RecordID, BTreeHeader, 336>;

/// A page in a B+Tree can either be an inner or a leaf page. This is reflected in this enum.
#[repr(align(4096))]
#[derive(Debug, Clone)]
pub enum Page {
    INNER(InnerPage),
    LEAF(LeafPage),
}

impl<ValueType: Copy, HeaderType, const CAP: usize> GenericBTreePage<ValueType, HeaderType, CAP> {
    /// We suggest to use of this helper function
    /// Also have a look at the methods of [BasePage] in lib.rs, such as [BasePage::read] and
    /// [BasePage::update]!
    fn insert(&mut self, record: BTreeRecord<ValueType>, slot: usize) -> Result<(), DatabaseError> {
        // Test if space
        if self.len() == Self::CAPACITY {
            return Err(DatabaseError::PageFull);
        }

        // Test if slot valid
        if slot > self.length {
            return Err(DatabaseError::InvalidSlotID(SlotID(slot as u16)));
        }

        // Move records to the right if necessary
        let length = self.len();
        self.records.copy_within(slot..length, slot + 1);

        // Then, write at insert_position.
        self.records[slot] = record;
        self.length += 1;
        Ok(())
    }
}

impl Default for InnerPage {
    fn default() -> Self {
        const INIT: BTreeRecord<PageID> = BTreeRecord {
            key: 0,
            value: PageID(0),
        };
        InnerPage::new(PageID(0), [INIT; InnerPage::CAPACITY], 0, ())
    }
}

impl Default for LeafPage {
    fn default() -> Self {
        const INIT: BTreeRecord<RecordID> = BTreeRecord {
            key: 0,
            value: RecordID {
                page_id: PageID(0),
                slot_id: SlotID(0),
            },
        };
        LeafPage::new(
            PageID(0),
            [INIT; LeafPage::CAPACITY],
            0,
            BTreeHeader {
                left: None,
                right: None,
            },
        )
    }
}

impl Default for Page {
    fn default() -> Self {
        Page::LEAF(LeafPage::default())
    }
}

mod btree;

mod advanced_tests_index;
mod basic_tests_index;
