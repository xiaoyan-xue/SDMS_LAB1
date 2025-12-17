// This file will be replaced by the runner

#[cfg(test)]
mod basic_tests {
    use crate::index::*;

    #[test]
    fn insert_into_root() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
        tree.insert(&mut buffer, 42, RecordID::new(42u32.into(), 0.into()));
        tree.insert(&mut buffer, 13, RecordID::new(13u32.into(), 0.into()));
        tree.insert(&mut buffer, 37, RecordID::new(37u32.into(), 0.into()));

        assert_eq! {tree.lookup(&buffer, 42), Some(RecordID::new(42u32.into(), 0.into())), "RecordID 42 that was inserted with key 42 should be found." };
        assert_eq! { tree.lookup(&buffer, 1), None, "Key 1 was not inserted and should not be found" };
    }

    #[test]
    fn overwrite_in_root() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
        tree.insert(&mut buffer, 37, RecordID::new(37u32.into(), 0.into()));
        tree.insert(&mut buffer, 13, RecordID::new(13u32.into(), 0.into()));

        tree.insert(&mut buffer, 42, RecordID::new(42u32.into(), 0.into()));
        assert_eq! {tree.lookup(&buffer, 42), Some(RecordID::new(42u32.into(), 0.into())), "RecordID 42 that was inserted with key 42 should be found." };
        tree.insert(&mut buffer, 42, RecordID::new(13u32.into(), 0.into()));
        assert_eq! {tree.lookup(&buffer, 42), Some(RecordID::new(13u32.into(), 0.into())), "Key 42 should be overwritten with RecordID 13." };

        assert_eq! {tree.lookup(&buffer, 69), Some(RecordID::new(69u32.into(), 0.into())), "RecordID 69 that was inserted with key 69 should be found." };
        assert_eq! {tree.lookup(&buffer, 37), Some(RecordID::new(37u32.into(), 0.into())), "RecordID 37 that was inserted with key 37 should be found." };
        assert_eq! {tree.lookup(&buffer, 13), Some(RecordID::new(13u32.into(), 0.into())), "RecordID 13 that was inserted with key 13 should be found." };
        assert_eq! { tree.lookup(&buffer, 1), None, "Key 1 was not inserted and should not be found" };
    }

    #[test]
    fn single_split() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        for i in 0..(LeafPage::CAPACITY as i32) + 1 {
            tree.insert(&mut buffer, i, RecordID::new((i as u32).into(), 0.into()));
            let lookup_result = tree.lookup(&buffer, i);
            assert! {lookup_result.is_some(), "RecordID that was just inserted should be found."};
            assert_eq! {tree.lookup(&buffer, i), Some(RecordID::new((i as u32).into(),0.into())), "Correct RecordID for key should be returned."};
        }
        assert_eq! {buffer.len(), 3, "When inserting Page::CAPACITY+1 items into the tree, exactly 3 pages should be created."};
    }

    #[test]
    fn multi_split() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        for i in 0i32..(LeafPage::CAPACITY as i32) * 3 + 1 {
            tree.insert(&mut buffer, i, RecordID::new((i as u32).into(), 0.into()));
            let lookup_result = tree.lookup(&buffer, i);
            assert! { lookup_result.is_some(), "RecordID that was just inserted should be found." };
            assert_eq! { tree.lookup(&buffer, i), Some(RecordID::new((i as u32).into(),0.into())), "Correct RecordID for key should be returned." };
        }
    }

    #[test]
    fn create_inner_nodes() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        for i in 0i32..(LeafPage::CAPACITY as i32 * InnerPage::CAPACITY as i32 * 2) + 1 {
            tree.insert(&mut buffer, i, RecordID::new((i as u32).into(), 0.into()));
        }

        for i in 0i32..(LeafPage::CAPACITY as i32 * InnerPage::CAPACITY as i32 * 2) {
            let lookup_result = tree.lookup(&buffer, i);
            assert! { lookup_result.is_some(), "RecordID that was just inserted should be found." };
            assert_eq! { tree.lookup(&buffer, i), Some(RecordID::new((i as u32).into(),0.into())), "Correct RecordID for key should be returned." };
        }
    }

    #[test]
    fn range_scan_single_node() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        tree.insert(&mut buffer, 69, RecordID::new(69u32.into(), 0.into()));
        tree.insert(&mut buffer, 45, RecordID::new(45u32.into(), 0.into()));
        tree.insert(&mut buffer, 13, RecordID::new(13u32.into(), 0.into()));
        tree.insert(&mut buffer, 37, RecordID::new(37u32.into(), 0.into()));

        let range_result = tree.range_lookup(&buffer, (35, 45));

        assert_eq! { range_result.len(), 2, "Result vector length should be exactly 2." };
        assert_eq! { range_result[0], RecordID::new((37 as u32).into(),0.into()), "First result should be RecordID(32)" };
        assert_eq! { range_result[1], RecordID::new((45 as u32).into(),0.into()), "First result should be RecordID(45)" };
    }

    #[test]
    fn larger_range_scan() {
        let mut buffer: Vec<Page> = Vec::new();
        let mut tree = UniqueBPlusTree::new(&mut buffer);

        for i in (0..LeafPage::CAPACITY as i32 * 3).step_by(2) {
            tree.insert(&mut buffer, i, RecordID::new((i as u32).into(), 0.into()));
        }

        let min = LeafPage::CAPACITY as i32 / 2;
        let max = LeafPage::CAPACITY as i32 / 2 * 5;
        let range_result = tree.range_lookup(&buffer, (min, max));

        let expected_length = LeafPage::CAPACITY + (min % 2 == 0) as usize;

        assert_eq! { range_result.len(), expected_length};

        let min_found = min as u32 + !(min % 2 == 0) as u32;

        for i in 0..expected_length as u32 {
            assert_eq! { range_result[i as usize],
            RecordID::new((min_found + 2 * i).into(), 0.into()),
            "Result vector at position {} should contain RecordID({}, 0)",
            i, min_found + 2 * i };
        }
    }
}
