# M6 Benchmark Methodology

## What is measured

The `tests/benchmark.rs` harness measures **parse + translate** wall-clock
time for a curated set of fixtures. Compilation and execution times are
already exercised by the pipeline test files
(`cobol_pipeline.rs`, `python_pipeline.rs`, `cpp_pipeline.rs`,
`multi_lang_pipeline.rs`) — they are correctness gates, not benchmarks.

## How to reproduce

    cargo test --release --test benchmark -- --nocapture

The `--release` flag is required for meaningful numbers; debug builds are
roughly 10-100x slower and not comparable.

## What is recorded

For each fixture, the harness prints one line:

    <fixture directory> (<source size in bytes>)  <microseconds>

A `TOTAL` line follows per target.

## Baseline rules

- Numbers are **baseline**, not acceptance criteria. A regression check
  compares against the previously recorded baseline, allowing a modest
  tolerance (20 percent) for machine variance.
- The only hard gate in the harness is a **sanity bound** — the entire
  corpus must translate in under 5 seconds. This catches pathological
  regressions without rejecting realistic hardware variance.
- Compare only numbers from the same build (debug vs release) and the
  same corpus version.

## Environment

Record at the time of benchmarking:

- Rust toolchain (`rustc --version`)
- OS and CPU (`Get-ComputerInfo` on Windows, `uname -a` elsewhere)
- g++ version if benchmarking C++ compilation separately (`g++ --version`)
- Python version if benchmarking Python execution separately (`python --version`)

The harness itself prints the cargo package version and profile; that plus
the toolchain output is the minimum viable environment record.

## Negative-test contract

`tests/negative_cases.rs` locks in the honest-failure guarantees:

- Truly unknown statements (`FOOBAR BAZ`) return Err from the parser.
- `SUBTRACT`, `MULTIPLY`, `DIVIDE` return Err.
- `EXEC SQL` parses but the Rust translator emits `// Unsupported statement`.
- `COMPUTE` parses but the Rust translator emits `// COMPUTE target = expr`.
- `ADD ABC TO X` parses and produces a `bad_numeric` UnsupportedRecord.
- A valid program produces no UnsupportedRecords.

## What is NOT in scope for M6.1

- Cross-machine absolute timings
- Compilation vs. execution time separation (M6.2+)
- Large-corpus scaling (M6.3+)
- Memory measurements (M6.3+)

These can be added incrementally without breaking the baseline contract.
