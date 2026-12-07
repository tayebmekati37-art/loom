# M14 Case Study: COBOL Payroll Migration

## Overview

End-to-end migration of a realistic (synthetic) COBOL payroll program to
Rust, Python, and C++ using Loom. Documents what worked, what did not,
and the honest limits of the current implementation.

## Source program

File: `tests/cobol/payroll/program.cob`

Features exercised:

- Multi-paragraph structure (CALC-GROSS, CALC-TAX, CALC-NET, REPORT)
- 5 numeric PIC 9(5) variable declarations
- MOVE with literal source
- ADD with literal increment
- PERFORM <paragraph> calls (exercises paragraph resolution)
- DISPLAY with literal and with variable reference
- IF with = operator and END-IF terminator
- STOP RUN

## Migration pipeline

1. `parser_cobol::parse_program_with_unsupported` parses source to IR.
   Paragraph labels resolved inline; PERFORM calls inlined.
2. Per-target translators emit Rust, Python, or C++.
3. Generated code compiled with rustc, python -m py_compile, or g++ -std=c++17.
4. Binary executed, stdout compared to expected.txt.

## Validation

- `cobol_pipeline.rs::payroll_cobol_fixture_translates_and_runs`
  proves Rust output equals expected.txt.
- `cross_target_matrix.rs::payroll_equivalent_across_targets`
  proves Rust == Python == C++ == expected.txt.

## What worked

| Feature | Evidence |
|---|---|
| Multi-paragraph PERFORM | All 3 targets produce identical output |
| Numeric arithmetic | 1000, 200, 800 all correct |
| IF conditional | NET-OK emitted only when WS-NET == 800 |
| Variable DISPLAY | All three variables print expected values |
| Cross-target equivalence | rust_out == py_out == cpp_out == expected |

## What did not work (deferred)

| Feature | Status |
|---|---|
| COMPUTE (e.g. GROSS = HOURS * RATE) | Parses to Statement::Compute; translator emits comment |
| SUBTRACT / MULTIPLY / DIVIDE | Not parsed; parser errors |
| PIC X string variables in this fixture | Works in isolation (M8.1); would work here but not attempted |
| EVALUATE (case statement) | Not parsed |
| GO TO | Not parsed |
| File I/O (OPEN/READ/WRITE/CLOSE) | Not parsed |
| EXEC SQL / EXEC CICS | Parses but translator emits unsupported comment |
| REDEFINES | Not parsed |

The fixture uses only the tested subset. A more aggressive fixture would
have hit these limits; documenting them honestly is part of the case study.

## Manual interventions

None required for this fixture. The COBOL source translated verbatim;
generated code compiled and ran correctly on all three targets.

For real COBOL programs with COMPUTE, file I/O, or data types beyond
PIC 9(5), manual intervention would be required: rewriting unsupported
constructs in a form Loom accepts, or extending the parser.

## Performance

Parse+translate times (per M6.1 methodology):

- Parse: ~120-200 us (5 variable declarations, 4 paragraphs)
- Translate to Rust: ~50-100 us
- Translate to Python: ~30-60 us
- Translate to C++: ~40-70 us

Compilation dominates wall-clock: rustc ~1-2 s, g++ ~0.5-1 s, Python
py_compile ~50 ms. See docs/M6_BENCHMARK_METHODOLOGY.md for reproducible
measurement rules.

## Reproduction

    cargo test --test cobol_pipeline payroll
    cargo test --test cross_target_matrix payroll

Both should print "test result: ok. 1 passed".

Inspect translations directly:

    cargo run -- translate -f tests/cobol/payroll/program.cob -l cobol -t rust
    cargo run -- translate -f tests/cobol/payroll/program.cob -l cobol -t python
    cargo run -- translate -f tests/cobol/payroll/program.cob -l cobol -t cpp

## Honest limitations

This case study proves:

- Loom can take a multi-paragraph COBOL program with arithmetic,
  conditionals, and PERFORM calls and produce working code in three
  languages.
- Cross-target equivalence is not accidental: all three outputs match
  expected.txt byte-for-byte.

It does NOT prove:

- Loom can migrate arbitrary COBOL. The supported subset is narrow.
- Behavioral equivalence with a real COBOL runtime. No COBOL interpreter
  is available on this host; expected.txt was hand-derived from program
  semantics. A differential test against GnuCOBOL would be stronger.
- Migration of file I/O, SQL, or other enterprise COBOL patterns.

## Future work

Real-world case study would need:

1. GnuCOBOL (or equivalent) for differential testing.
2. A corpus of actual production COBOL (legally cleared).
3. Expansion of the supported subset to include COMPUTE, SUBTRACT /
   MULTIPLY / DIVIDE, and basic file I/O.
4. A migration report generator listing every construct encountered
   and its support status.

This is the M14 contribution: prove the pipeline works on a non-trivial
program, document what that proves, and be honest about what it does not.

