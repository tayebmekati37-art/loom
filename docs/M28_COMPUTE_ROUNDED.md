# M28 - COBOL COMPUTE ROUNDED

Adds ROUNDED keyword on COMPUTE: half-away-from-zero rounding at the target
PIC scale.

## Syntax supported

    COMPUTE <target> ROUNDED = <expr>

The ROUNDED keyword must follow the target name, then `=` then the expression.
Uses the target variable's PIC scale for rounding precision (from M24/M27).

## What changed

### IR (src/ir.rs)
- New Statement::ComputeRounded { target, expr, scale }
- Naming function gains ComputeRounded => "ComputeRounded"

### Parser (src/parser_cobol.rs)
- "compute" arm: detects ROUNDED at parts[2] (case-insensitive); requires
  `=` at parts[3]; emits ComputeRounded with scale 0 placeholder
- New normalize_computes() post-pass: resolves scale from the target
  variable's PicType via lookup_pic_info; bails if target not numeric
- Called right after truncate_moves in parse_program_with_unsupported

### Translators
All three compute the rounded value directly:
- Rust: `(expr.signum() * 0.5 + expr).trunc()` at scale 0, or
  `(expr * factor + expr.signum() * 0.5).trunc() / factor` at scale>0
- Python: `int(expr + (0.5 if expr >= 0 else -0.5))` at scale 0, or
  `int(expr * factor + (0.5 if expr >= 0 else -0.5)) / factor`
- C++: `std::round(expr)` (COBOL half-away-from-zero = std::round) at scale 0,
  or `std::round(expr * factor) / factor`

### main.rs
- collect_variables gains ComputeRounded arm (that match has no wildcard).

## Verification

New fixture tests/cobol/compute_rounded/:

    COMPUTE WS-R1 ROUNDED = 5.375 / 1   PIC 9(5)V99 -> 5.38
    COMPUTE WS-R2 ROUNDED = -5.375 / 1  PIC S9(5)V99 -> -5.38
    COMPUTE WS-R3 ROUNDED = 5.625 / 1   PIC 9(5)V99 -> 5.63
    COMPUTE WS-R4 ROUNDED = 5.5 / 1     PIC 9(5)    -> 6

Values chosen as exact binary fractions (43/8, -43/8, 45/8, 11/2) to avoid
f64 precision issues, and ending in .5 to test the half-away-from-zero rule.

2 new tests in cobol_pipeline.rs (Rust + Python), 1 in cross_target_matrix.rs.

## Known limitations

- No COMPUTE <target> = expr ROUNDED (ROUNDED at end) - COBOL syntax allows
  this variant; M28 only supports `COMPUTE target ROUNDED = expr`.
- No truncation for scale=0 on non-ROUNDED COMPUTE (matches M27 limit)
- No `ROUNDED` combined with unsigned-target abs - ROUNDED only operates on
  the computed value; abs from M27 applies at MOVE time
- No interaction with OTHERS: COMPUTE ROUNDED does not use the M25
  try_normalize_move path (it's its own IR variant)
- No ON SIZE ERROR / overflow check

## Files changed

- src/ir.rs - ComputeRounded variant + naming arm
- src/parser_cobol.rs - compute arm ROUNDED + normalize_computes
- src/translate_rust.rs - ComputeRounded arm
- src/translate_python.rs - ComputeRounded arm
- src/translate_cpp.rs - ComputeRounded arm
- src/main.rs - collect_variables ComputeRounded arm
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/compute_rounded/ - new fixture
- docs/M28_COMPUTE_ROUNDED.md - this document
