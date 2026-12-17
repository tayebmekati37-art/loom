# Loom Project Status

Final state at M15 completion.

## Delivered
- M1 (SSA fix)
- M2 (IR invariants + unsupported)
- M3 (COBOL -> Rust)
- M4 (RPG/PLI -> Rust)
- M5 (Python + C++ targets)
- M6 (test suite + benchmarks)
- M7 (dataflow)
- M8 (ownership)
- M9 (Windows API model)
- M12 (Windows safety analyzer)
- M13 (safe abstractions)
- M14 (migration case study)
- M15 (upstream contribution)

## Partial
- M10 (driver POC scaffold; build blocked on toolchain API alignment â€” docs/M10_DRIVER_POC.md)

## Deferred
- M11 (C/C++ -> Rust driver â€” depends on working M10 build)

## Targets: Rust (primary), Python, C++
## Sources: COBOL, RPG, PL/I
## Test corpus:
- 25 lib tests
- 6 cobol_pipeline, 8 multi_lang_pipeline
- 7 python_pipeline, 6 cpp_pipeline
- 6 cross_target_matrix (equivalence across Rust/Python/C++)
- 13 ssa_loops, 10 interpreter_tests, 6 dataflow_tests
- 17 windows_model, 10 windows_safety + 2 CLI
- 12 safe_abstraction (8 spec + 4 compile)
- 8 negative_cases
- Full cargo test green

## Honest gaps
- WDK-toolchain alignment (M10)
- Kernel-mode driver work (M11, blocked on M10)
- COBOL COMPUTE / EXEC SQL / COPY / REDEFINES / EVALUATE / GO TO / file I/O unsupported
- No COBOL interpreter for differential testing
- No formal safety proof â€” M12/M13 are structural analyzers, not verifiers

## Public-repo rule (added M15.2)

**Never create issues, PRs, or comments on any public repository.**
- Upstream "submissions" stay local artifacts under docs/ unless a private
  channel is explicitly chosen.
- Any script that calls `gh issue create` / `gh pr create` must target
  only private repos and must require an interactive confirmation step.
- M15.2 retracted issue #779 from microsoft/windows-drivers-rs after it was filed publicly in error.
