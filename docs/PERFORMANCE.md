# Virtual list regression checks

Run the same headless workload as CI from the repository root.

```sh
cargo test --locked --bench virtual_list
```

Use `cargo bench --locked --bench virtual_list` for an optimized run. Compare runs on the same machine with the same profile. Rendering uses GPUI's test platform, so timings measure the simulated update, layout and drawing work. They exclude a native GPU swap and display latency.

The workload renders a 360-pixel viewport with 30-pixel rows, then moves to 100 equally spaced positions ending on the final item. Measurement and overscan can invoke the row factory more than once per item. The benchmark fails when it misses the last item, makes no meaningful progress or exceeds an average of 64 callbacks per jump. A separate unit test covers a 100,000-record `DataTable` and bounds callback counts at both ends.

## Reference run

A Windows x86-64 development build using GPUI 0.3.0 and Rust 1.101.0 with debug symbols disabled produced the following measurements during development.

| Records | Initial callbacks | Callbacks over 100 jumps | Median | 95th percentile | Last zero-based index |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1,000 | 14 | 1,498 | 1,033 µs | 1,146 µs | 999 |
| 100,000 | 14 | 1,499 | 1,079 µs | 1,283 µs | 99,999 |

These measurements describe a single run. Wall-clock times vary by machine and load. CI reports callback counts and timings for each OS and retains each run's text output for 30 days. The pass criteria use counts and reachability so differences in runner speed do not cause failures.
