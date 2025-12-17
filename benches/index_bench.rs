// This file will be replaced by the runner

use criterion::{Criterion, criterion_group, criterion_main};

fn bench_insert_lookup_large(c: &mut Criterion) {
    c.bench_function("insert_lookup_large", |b| {
        // Set up the random number generator and key/value distributions
        // We use a fixed seed for reproducibility.
        b.iter(|| {
            // Insert a large number of random key/value pairs.
            // In between inserting, test that the values are inserted correctly by looking them up.
            // Regularly but less often, also test a range lookup.
            // Hints:
            // - We insert enough values to make sure that the tree reaches height 3.
            // - The key range is chosen in a way that ensures overwrites will happen regularly.
        });
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(std::time::Duration::from_secs(3))
        .measurement_time(std::time::Duration::from_secs(60))
        .sample_size(11);
    targets =  bench_insert_lookup_large
}
criterion_main!(benches);
