# Rose Engine — Performance Benchmark

## Test Environment

- Repository: https://github.com/Thirtexe/Rose
- Branch: `main`
- Commit: `191bd1bd66ac6c1d9b366a6ca3b53a696588bb61`
- OS: Ubuntu 24.04.5
- Architecture: AArch64
- CPU: 6 × Neoverse-N1
- Rust: `rustc 1.97.1`
- Build: Release

## Execution Speed

Engine-level Criterion measurements. Engine creation is excluded; parsing and evaluation are included.

| Operation | Execution Time |
|---|---:|
| `not(0)` | 1.048 µs |
| `and(1,1)` | 1.347 µs |
| `or(1,0)` | 1.390 µs |
| `xor(1,0)` | 1.416 µs |
| `log(1)` | 1.095 µs |
| `mux(and(1,1),0)` | 6.664 µs |
| Nested `not`, depth 8 | 11.912 µs |
| Nested `not`, depth 32 | 94.762 µs |
| Nested `not`, depth 64 | 305.900 µs |

## Memory Usage and CLI Performance

Peak RAM (RSS) and wall-clock time. Wall-clock time includes process startup, file handling, execution, and JSON output.

| Input | Wall Time | Peak RAM |
|---|---:|---:|
| 1 line — no log | 2.410 ms | 9.027 MiB |
| 1,000 lines — no log | 3.793 ms | 9.043 MiB |
| 10,000 lines — no log | 16.366 ms | 9.156 MiB |
| 100,000 lines — no log | 139.382 ms | 9.703 MiB |
| 1 line — with log | 2.510 ms | 9.156 MiB |
| 1,000 lines — with log | 3.635 ms | 9.156 MiB |
| 10,000 lines — with log | 15.120 ms | 9.312 MiB |
| 100,000 lines — with log | 125.273 ms | 9.453 MiB |

## Benchmark Methodology

- Engine benchmarks: Criterion, 10 samples with 1 second per sample.
- CLI benchmarks: median of 3 runs.
- All measurements used optimized Release builds.

## Notes

- Maximum observed memory usage: **9.703 MiB**.
- 100,000-line CLI workloads completed in **125.273–139.382 ms**.
- Results are specific to the test hardware and software environment.