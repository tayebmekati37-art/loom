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

## Compilation-time measurements (M6.3)

`tests/benchmark_compile.rs` measures **compilation time** for the
comprehensive fixture separately for each target. All three tests
are `#[ignore]`-gated because each invokes a real external compiler
and takes 2-15 seconds.

How to run:

    cargo test --release --test benchmark_compile -- --ignored --nocapture

This runs:
  - compile_time_rust   : `rustc -o <bin>`
  - compile_time_python : `python -m py_compile`
  - compile_time_cpp    : `g++ -std=c++17 -o <bin>`

What is measured:
  - Wall clock of the compiler subprocess only (not execution).
  - Source size emitted for that fixture.

What this is NOT:
  - Not a correctness gate. The pipeline tests already prove
    compilation succeeds; these tests just time it.
  - Not run by default `cargo test`. Only with --ignored.
  - Not cross-platform-absolute. Numbers vary by compiler version
    and machine. Record the toolchain version with the numbers.

Interpretation:
  - Rust:    typically 1-3s for a small file (opt-level matters).
  - Python:  typically 30-100ms (py_compile is fast).
  - C++:     typically 0.5-2s (g++ link time dominates).

If any of these regress by more than 50 percent on the same machine
and toolchain, suspect a change in the generated code (e.g. a new
statement arm that emits something heavy).

## Corpus additions in M6.3

`tests/cobol/multi_stmt/` is an 18-statement fixture exercising
MOVE, ADD, DISPLAY, IF, and sequential control flow in one program.
It is added to the cross-target equivalence matrix: Rust, Python,
and C++ outputs must all equal the expected.txt oracle.

M6.3 does not add new parser or translator features. It expands the
corpus and measures what already works.

Still deferred:
  - PERFORM across Python and C++ (paragraph resolution is
    Rust-only; a future milestone will port it).
  - Decimal PIC literals (MOVE 100.50 TO X parses 100.50 as a
    variable today; out of scope).
  - Nested IF (parser does not yet handle nested END-IF).
