# Rose Engine v0.1.1 performance benchmark

This report compares the previous build with v0.1.1 on identical inputs. Both builds have the same language features, so the differences below are not caused by new features.

## Summary

- **Memory:** peak RSS is 58% lower at 1M lines and 61% lower at 10M lines (simple gates: 65.6 → 27.5 MiB and 624.4 → 242.7 MiB).
- **Speed:** 1-8% faster on large inputs. Comment-heavy files run about 2x faster (1.423 s → 0.675 s at 10M lines).
- **Small programs:** at about 1,000 lines or fewer, differences are within run-to-run noise. At 10,000 lines: 6% less time and 6% less memory.
- **Cost per statement (v0.1.1):** about 1.2-1.3 µs per built-in gate statement and about 3.2 µs per user-gate call.

## Environment

| Item | Value |
|---|---|
| OS / arch | Ubuntu 24.04.5 LTS, aarch64 |
| CPU / RAM | ARM Neoverse-N1, 6 cores, 8,222,344 kB |
| Machine type | hosted sandbox (shared, scheduler noise possible) |
| Rust | rustc 1.97.1, cargo 1.97.1 |
| Dependencies | clap 4.6.10, regex 1.13.2, serde 1.0.230, serde_json 1.0.157 |
| Build | `cargo build --release`, default release profile |
| Binary size | 3,418,752 B (previous), 3,419,416 B (v0.1.1) |

## Method

- Every run measures wall time (Python `time.perf_counter()` around the process) and peak RSS (GNU `time`, `%M`). Stdout is discarded.
- 52 workloads (up to 1M lines): **10 runs** per version. The two versions alternate order on every repetition.
- 16 large workloads (5M and 10M lines): **3 runs** per version.
- Tables show the median. Wall time includes process startup (about 1.8 ms), file reading, evaluation and output formatting.
- All runs exited with code 0.

```sh
cargo build --release
/usr/bin/time -f '__RSS__ %M' ./target/release/rose-engine INPUT.roz > /dev/null
```

## Results: previous vs v0.1.1

| Workload | Lines | Time (previous → v0.1.1) | Time Δ | Peak RSS MiB (previous → v0.1.1) | RSS Δ |
|---|---:|---|---:|---|---:|
| simple gates | 1,000 | 3.925 ms → 3.844 ms | -2.06% | 3.590 → 3.551 | -1.09% |
| simple gates | 10,000 | 17.217 ms → 16.126 ms | -6.34% | 4.148 → 3.906 | -5.84% |
| simple gates | 100,000 | 147.331 ms → 136.603 ms | -7.28% | 9.727 → 6.012 | -38.19% |
| simple gates | 1,000,000 | 1.437 s → 1.329 s | -7.48% | 65.570 → 27.453 | -58.13% |
| simple gates | 10,000,000 | 14.332 s → 13.437 s | -6.25% | 624.363 → 242.730 | -61.12% |
| comments | 1,000,000 | 147.050 ms → 69.698 ms | -52.60% | 65.867 → 27.539 | -58.19% |
| comments | 10,000,000 | 1.423 s → 674.761 ms | -52.57% | 633.262 → 251.934 | -60.22% |
| `log` | 10,000,000 | 12.944 s → 11.946 s | -7.71% | 605.488 → 244.211 | -59.67% |
| mixed gates | 10,000,000 | 14.356 s → 13.181 s | -8.18% | 617.273 → 235.484 | -61.85% |
| user-gate calls | 10,000,001 | 33.283 s → 31.684 s | -4.80% | 605.234 → 223.512 | -63.07% |
| variable definitions | 10,000,000 | 14.757 s → 14.444 s | -2.12% | 2062.230 → 1903.746 | -7.69% |
| variable definitions + lookups | 20,000,000 | 21.324 s → 20.029 s | -6.07% | 2662.348 → 2123.410 | -20.24% |
| chain of 40 gates, 100k calls | 100,040 | 6.247 s → 6.091 s | -2.49% | 9.846 → 6.139 | -37.65% |
| full adder, 100k calls | 100,003 | 1.912 s → 1.888 s | -1.28% | 10.211 → 6.430 | -37.03% |

## Derived metrics (10M-line workloads, time / lines)

| Statement type | previous | v0.1.1 |
|---|---:|---:|
| simple built-in gate | 1.43 µs | 1.34 µs |
| `log` | 1.29 µs | 1.19 µs |
| mixed built-in gates | 1.44 µs | 1.32 µs |
| user-gate call | 3.33 µs | 3.17 µs |
| variable definition | 1.48 µs | 1.44 µs |
| comment line | 0.142 µs | 0.068 µs |
| peak RSS per 9-byte line | 65.5 B | 25.5 B |

v0.1.1 processes about 745,000 simple statements per second.

## Scaling

- **Variables:** definition cost stays between 1.2 µs (50,000 variables) and 1.4 µs (10M variables). Total time grows linearly, with no quadratic behavior. 10M variables use about 1.9 GiB.
- **Deep nesting** (`not(not(...))` on one line, median ms, v0.1.1): depth 8: 2.350, depth 32: 2.357, depth 64: 2.588, depth 100: 3.033, depth 150: 3.846. About 1.8 ms of that is process startup. Beyond depth 64, cost grows faster than linearly.
- **Wide expressions** (balanced `and` trees, v0.1.1): depth 10: 5.071 ms, depth 12: 14.217 ms, depth 14 (16,383 gates): 58.665 ms. Each +2 levels is about 4x the gates and 4-5x the time after subtracting startup, so close to linear in expression size.

## Correctness

Both versions passed the same checks: built-in gate results, user-gate output, variable reassignment output, the depth-limit error, and the unknown-name error. Outputs, success flags and exit codes matched.
