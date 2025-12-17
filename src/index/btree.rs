use crate::index::*;
use crate::{PageID, RecordID};

impl UniqueBPlusTree {
    /// Creates the initial B+-Tree where the root node is a leaf. You should leave this as it is.
    ///
    /// # Arguments
    ///
    /// * `buffer`: The vector to store the pages in. The expectation here is that the vector is
    ///   empty, and this function adds the first page to it.
    ///
    /// returns: UniqueBPlusTree
    pub fn new(buffer: &mut Vec<Page>) -> Self {
        let tree = Self {
            root_page: PageID(0),
        };
        let root_page = Page::default();
        buffer.push(root_page);
        tree
    }

    /// Searches for the entry with the exact corresponding key and returns its RecordID
    /// or None if the key is not found in the tree.
    ///
    /// # Arguments
    ///
    /// * `buffer`: The buffer manager containing the b-tree's pages.
    /// * `key`: The key to search for.
    ///
    /// returns: `Option<RecordID>` Some(RecordID) if found and None otherwise.
    ///
    /// # Examples
    ///
    /// ```
    /// let mut buffer: Vec<Page> = Vec::new();
    /// let mut tree = UniqueBPlusTree::new(&mut buffer);
    ///
    /// tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
    /// let result = tree.lookup(&buffer, 69); // Some(RecordID(69, 0))
    /// ```
    pub fn lookup(&self, buffer: &Vec<Page>, key: i32) -> Option<RecordID> {
        todo!()
    }

    /// Searches for all keys in the specified min/max range (both inclusive) and returns a vector
    /// of all corresponding RecordIDs.
    ///
    /// # Arguments
    ///
    /// * `buffer`: The buffer manager containing the b-tree's pages.
    /// * `range`: The range to search for.
    ///
    /// returns: Vec<RecordID, Global>
    ///
    /// # Examples
    ///
    /// ```
    /// let mut buffer: Vec<Page> = Vec::new();
    /// let mut tree = UniqueBPlusTree::new(&mut buffer);
    ///
    /// tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
    /// let result = tree.range_lookup(&buffer, (0, 100)); // Vec([RecordID(69, 0)])
    /// ```
    pub fn range_lookup(&self, buffer: &Vec<Page>, range: (i32, i32)) -> Vec<RecordID> {
        todo!()
    }

    /// Insert a tuple with RecordID rid and key key into the BPlusTree. Overwrite the existing
    /// RecordID if the key already exists.
    ///
    /// # Arguments
    ///
    /// * `buffer`: The buffer manager containing the b-tree's pages.
    /// * `key`: The key to insert/update.
    /// * `rid`: The RecordID to insert.
    ///
    /// returns: ()
    ///
    /// # Examples
    ///
    /// ```
    /// let mut buffer: Vec<Page> = Vec::new();
    /// let mut tree = UniqueBPlusTree::new(&mut buffer);
    ///
    /// tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
    /// ```
    pub fn insert(&mut self, buffer: &mut Vec<Page>, key: i32, rid: RecordID) {
        todo!()
    }
}
