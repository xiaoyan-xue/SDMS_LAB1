// This file will be replaced by the runner
// Still you can add tests here for local testing
use crate::PageID;
use crate::kwaymerge::KwayPage;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

#[cfg(test)]
mod basic_tests {
    use crate::kwaymerge::basic_tests_kwmerge::*;
    use crate::kwaymerge::kwmerge;

    // ======================================== TEST MERGE ============================================

    /// Tests the merge algorithm by providing k already-sorted lists of pages.
    /// The pages are filled completely, meaning that page.len() == KwayPage::CAPACITY
    #[test]
    fn merge_full_pages_sorted() {
        let tot_pages = 100;
        for k in 2usize..21 {
            let pages = get_k_sorted_lists(k, tot_pages, 1000, 41);
            let mut out_pages = get_n_empty_pages(tot_pages, 2000, 42);
            let mut pages_to_merge: Vec<Option<usize>> = vec![];
            let stepsize = pages.len() / k;
            if stepsize == 0 {
                for i in 0..pages.len() {
                    pages_to_merge.push(Some(i));
                }
            } else {
                for i in 0..k {
                    pages_to_merge.push(Some(stepsize * i));
                }
            }
            kwmerge::merge(&mut pages_to_merge, stepsize, &pages, &mut out_pages);
            assert!(is_sorted(out_pages), "{}-way merge not sorted", k);
        }
    }

    /// Tests the merge algorithm by providing k already-sorted lists of pages.
    /// The page fill-factor is random, meaning that 1 <= page.len() <= KwayPage::CAPACITY
    #[test]
    fn merge_incomplete_pages_sorted() {
        let tot_pages = 100;
        for k in 2usize..21 {
            let pages = get_k_sorted_partial_lists(k, tot_pages, 1000, 42);
            let mut out_pages = get_n_empty_pages(tot_pages, 2000, 41);
            let mut pages_to_merge: Vec<Option<usize>> = vec![];
            let stepsize = pages.len() / k;
            if stepsize == 0 {
                for i in 0..pages.len() {
                    pages_to_merge.push(Some(i));
                }
            } else {
                for i in 0..k {
                    pages_to_merge.push(Some(stepsize * i));
                }
            }
            kwmerge::merge(&mut pages_to_merge, stepsize, &pages, &mut out_pages);
            assert!(is_sorted(out_pages), "{}-way merge not sorted", k);
        }
    }

    // ======================================== TEST SORT ============================================

    /// Tests the sort algorithm by providing n random pages.
    /// The pages are filled completely, meaning that page.len() == KwayPage::CAPACITY
    #[test]
    fn sort_full_pages_sorted() {
        let tot_pages = 100;
        for k in 2usize..21 {
            let pages = get_n_random_full_pages(tot_pages, 1000, 43);
            let mut out_pages = get_n_empty_pages(tot_pages, 2000, 45);
            kwmerge::sort(k, &pages, &mut out_pages);
            assert!(is_sorted(out_pages), "{}-way merge not sorted", k);
        }
    }

    /// Tests the sort algorithm by providing n random pages.
    /// The page fill-factor is random, meaning that 1 <= page.len() <= KwayPage::CAPACITY
    #[test]
    fn sort_incomplete_pages_sorted() {
        let tot_pages = 100;
        for k in 2usize..21 {
            let pages = get_n_random_partial_pages(tot_pages, 1000, 44);
            let mut out_pages = get_n_empty_pages(tot_pages, 2000, 49);
            kwmerge::sort(k, &pages, &mut out_pages);
            assert!(is_sorted(out_pages), "{}-way merge not sorted", k);
        }
    }
}

// ======================================== HELPER FUNCTIONS ============================================

// Function used to create k sorted lists from a total of n pages.
pub fn get_k_sorted_lists(k: usize, n: usize, startpid: usize, seed: u64) -> Vec<KwayPage> {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut pages = vec![];
    let mut pages_in_list = n / k;
    let mut count_page = 0;
    let extra = n % k; //Extra pages that the last list has
    for i in 0..k {
        let mut records: Vec<i32> = vec![];
        let mut records_in_list = pages_in_list * KwayPage::CAPACITY;
        if i == k - 1 {
            records_in_list = (pages_in_list + extra) * KwayPage::CAPACITY;
            pages_in_list += extra;
        }
        for _ in 0..records_in_list {
            records.push(rng.random_range(-1000..1000));
        }
        records.sort();
        // Split the records in pages_in_list pages
        let mut j = 0;
        while j < records_in_list {
            let mut page_records = [0; KwayPage::CAPACITY];
            for z in j..j + KwayPage::CAPACITY {
                page_records[z % KwayPage::CAPACITY] = records[z];
            }

            pages.push(KwayPage::new(
                PageID((startpid + count_page).try_into().unwrap()),
                page_records,
                KwayPage::CAPACITY,
                0,
            ));
            count_page += 1;
            j += KwayPage::CAPACITY;
        }
    }

    pages
}

// Function to get n empty pages (empty means that page.len() = 0) for the result of the merge phase.
pub fn get_n_empty_pages(n: usize, startpid: usize, seed: u64) -> Vec<KwayPage> {
    let mut pages = vec![];
    let mut rng = StdRng::seed_from_u64(seed);
    for i in 0..n {
        let mut records = [0; KwayPage::CAPACITY];
        for j in 0..KwayPage::CAPACITY {
            records[j] = rng.random_range(-1000..1000);
        }

        pages.push(KwayPage::new(
            PageID((startpid + i).try_into().unwrap()),
            records,
            0,
            0,
        ));
    }

    pages
}
// Function to get n randomly filled pages. Similar to 'get_k_sorted_lists', but here nothing
// is sorted.
pub fn get_n_random_full_pages(n: usize, startpid: usize, seed: u64) -> Vec<KwayPage> {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut pages = vec![];

    for i in 0..n {
        let mut records = [0; KwayPage::CAPACITY];

        for rec in records.iter_mut() {
            *rec = rng.random_range(-1000..1000);
        }

        pages.push(KwayPage::new(
            PageID((startpid + i).try_into().unwrap()),
            records,
            KwayPage::CAPACITY,
            0,
        ));
    }

    pages
}

// Function used to create k sorted lists from a total of n pages, however the pages will not be
// necessarily full.
pub fn get_k_sorted_partial_lists(k: usize, n: usize, startpid: usize, seed: u64) -> Vec<KwayPage> {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut pages = vec![];
    let mut pages_in_list = n / k;
    let mut count_page = 0;
    let extra = n % k; //Extra pages that the last list has
    for i in 0..k {
        let mut records: Vec<i32> = vec![];
        let mut records_in_list = pages_in_list * KwayPage::CAPACITY;
        if i == k - 1 {
            records_in_list = (pages_in_list + extra) * KwayPage::CAPACITY;
            pages_in_list += extra;
        }
        for _ in 0..records_in_list {
            records.push(rng.random_range(-1000..1000));
        }
        records.sort();
        // Split the records in pages_in_list pages
        let mut j = 0;
        while j < records_in_list {
            let fill_factor = rng.random_range(1..KwayPage::CAPACITY);
            let mut page_records = [0; KwayPage::CAPACITY];
            for z in j..j + fill_factor {
                page_records[z % KwayPage::CAPACITY] = records[z];
            }

            pages.push(KwayPage::new(
                PageID((startpid + count_page).try_into().unwrap()),
                page_records,
                fill_factor,
                0,
            ));
            count_page += 1;
            j += KwayPage::CAPACITY;
        }
    }
    pages
}

// Function to get n randomly partially filled pages.
pub fn get_n_random_partial_pages(n: usize, startpid: usize, seed: u64) -> Vec<KwayPage> {
    let mut rng = StdRng::seed_from_u64(seed);

    let mut pages = vec![];

    for i in 0..n {
        let fill_factor = rng.random_range(1..KwayPage::CAPACITY);
        let mut records = [0; KwayPage::CAPACITY];

        for i in 0..fill_factor {
            records[i] = rng.random_range(-1000..1000);
        }

        pages.push(KwayPage::new(
            PageID((startpid + i).try_into().unwrap()),
            records,
            fill_factor,
            0,
        ));
    }

    pages
}

pub fn is_sorted(outpages: Vec<KwayPage>) -> bool {
    if outpages[0].len() == 0 {
        panic!("First output page has lenght 0");
    }
    let mut last_record: Option<i32> = None;
    let mut empty_page_found = false;
    for p in outpages {
        if p.len() == 0 {
            empty_page_found = true;
            continue;
        }
        if empty_page_found && p.len() > 0 {
            panic!(
                "Output list contains a page with length > 0 after a page with length = 0. Output is not considered sorted."
            )
        }
        if let Some(last) = last_record
            && last > *p.read(0).unwrap()
        {
            return false;
        }
        for i in 0..p.length - 1 {
            if p.read(i) > p.read(i + 1) {
                return false;
            }
        }
        last_record = Some(*p.read(p.length - 1).unwrap());
    }

    return true;
}
