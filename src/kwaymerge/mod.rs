// This file will be replaced by the runner
// You can change the number of records in a KwayPage for testing and debugging purposes.

//! # The K-Way Merge Algorithm
//!
//! A k-way merge is an algorithm used in databases to efficiently sort tables. It can be seen as a
//! generalization of the well-known merge sort. In particular, the algorithm sorts k lists of pages
//! by merging them, one record at a time. The k lists that are being merged need to be already
//! sorted.
//!
//! The main idea behind the k-way merge is that only a limited number of main memory buffers are
//! available. As such, it is not possible to load the full table in memory and leverage a trivial
//! in-memory 'sort' function.
//!
//! ## Example
//! As an example, assume you have these 3 sorted lists available. For the sake of simplicity, the
//! lists contain integers instead of database pages:
//!
//! List 1: [3 8 9 10]
//! List 2: [1 2 7 15]
//! List 3: [0 6 11 12]
//! Result: []
//!
//! The k-way merge algorithm starts from the first element of each list and looks for the minimum.
//! In this example, the first element that will be added to the result is '0' from List 3. The
//! result after the first step of the k-way merge is shown below:
//!
//! List 1: [3 8 9 10]
//! List 2: [1 2 7 15]
//! List 3: [6 11 12]
//! Result: [0]
//!
//! The algorithm proceeds with the same logic until all lists are exhausted. In order for the final
//! result to be sorted, it is necessary that the starting lists are already sorted.
//!
//! In a database, the concept is the same, but instead of integers, the k lists contain database
//! pages.
//! The constraint is that you can only load k pages (one from each list) at a time in main memory
//! (+1 page to hold the output).
//!
//! ## Your Task
//!
//! In this assignment, you are required to implement a simplified k-way merge by using two
//! functions: [kwmerge::sort] and [kwmerge::merge]. If you are already familiar with a classic
//! merge sort, this separation should not come as a surprise to you.
//!
//! The 'merge' function should implement the algorithm described above. It consumes k sorted lists
//! of pages and returns a single, fully sorted output list of pages.
//!
//! The 'sort' function receives as input a vector of pages that need to be sorted and recursively
//! makes use of the 'merge' function to sort it. While you are provided the full vector at once, we
//! expect you to sort it by following the k-way merge algorithm. Not doing so will result in not
//! passing the tests.

use crate::BasePage;
pub type KwayPage = BasePage<i32, u8, 10>;

pub mod kwmerge;

pub mod advanced_tests_kwmerge;
pub mod basic_tests_kwmerge;
