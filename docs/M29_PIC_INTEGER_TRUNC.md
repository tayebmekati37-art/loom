# M29 - COBOL PIC integer (scale=0) truncation

Extends M24/M25/M27/M28 scaling to integer-Numeric targets. Previously,
scale=0 targets (PIC 9(5), PIC S9(5)) passed float sources through without
truncation; COBOL truncates them to integers on assignment.

## COBOL semantics now enforced

| Statement | Before M29 | After M29 |
|---|---|---|
| MOVE 5.25 TO WS-I (PIC 9(5)) | 5.25 | 5 |
| MOVE -5.25 TO WS-I (unsigned) | 5.25 (abs) | 5 (abs+trunc) |
| MOVE WS-F TO WS-I (WS-F=5.25) | 5.25 | 5 (runtime trunc) |
| MOVE WS-F TO WS-I ROUNDED (5.25) | 5.25 | 5 (round to 5) |
| MOVE WS-F TO WS-I ROUNDED (5.5) | 5.5 | 6 (half away from 0) |
| MOVE WS-F TO WS-I (WS-F=5.75) | 5.75 | 5 (trunc) |

## What changed

### Parser (src/parser_cobol.rs) - try_normalize_move
- Removed `if scale > 0` guard on truncate_float / round_float calls
  (truncate_float(f, 0) = f.trunc() - integer truncation; round_float(f, 0)
  = half-away-from-zero to integer).
- Changed `Source::Variable(_)` branches from conditional
  `if scale > 0 || !signed` to unconditional — all variable-source numeric
  MOVEs emit MoveScaled now, so runtime truncation/rounding applies at
  scale=0 too.

### Translators - MoveScaled scale==0 branch
- Rust: `(abs_expr).trunc()` (or `(abs_expr + abs_expr.signum()*0.5).trunc()`
  for ROUNDED)
- Python: `int(abs_expr)` (or `int(abs_expr + (0.5 if abs_expr >= 0 else
  -0.5))`)
- C++: `std::trunc(abs_expr)` (or `std::round(abs_expr)` - std::round is
  half-away-from-zero)

### Breaking fixture update
tests/cobol/float_literals/expected.txt: 5.25 / 5 / 5.25 / 10.5 ->
5 / 5 / 5 / 10.5
- MOVE 5.25 TO WS-A (PIC 9(5)): 5.25 -> 5 (truncate at scale 0)
- MOVE -5 TO WS-B (PIC 9(5)): 5 -> 5 (unchanged - integer source)
- MOVE -5.25 TO WS-C (PIC 9(5)): 5.25 -> 5 (abs+trunc)
- COMPUTE WS-D = 5.25 * 2 (PIC 9(5)): 10.5 -> 10.5 (unchanged - COMPUTE
  path still not truncated; documented gap)

## Verification

New fixture tests/cobol/pic_integer_trunc/ - 5 outputs:
- MOVE 5.25 TO WS-I1 (PIC 9(5)) -> 5
- MOVE -5.25 TO WS-I2 (PIC 9(5), unsigned) -> 5
- MOVE WS-SRC (=5.25) TO WS-I3 -> 5
- MOVE WS-SRC (=5.5) TO WS-I4 ROUNDED -> 6
- MOVE WS-SRC (=5.75) TO WS-I5 -> 5

2 new tests in cobol_pipeline.rs (Rust + Python), 1 in cross_target_matrix.rs.

## Known limitations

- **COMPUTE not truncated**: `COMPUTE WS-I = 5.25 + 0` (PIC 9(5)) still
  produces 5.25. Only MOVE path is truncated. Same COMPUTE gap since M24.
- **ROUNDED on COMPUTE with scale=0** works via M28 ComputeRounded
  (scale=0 branch emits round). But non-ROUNDED COMPUTE still no truncate.
- **No ON SIZE ERROR** - overflow detection absent.
- **Integer overflow wraps silently** - e.g. MOVE 123456 TO PIC 9(5) is
  undefined behavior (f64 stores 123456, Rust prints 123456, COBOL would
  raise ON SIZE ERROR). Not modeled.
- **Interpreter / SSA / optimizer** wildcard-skip MoveScaled (M25v2 note).
  The COBOL → compiler pipeline path is what runs.
- **Signedness of source ignored** - only target signedness matters for abs.
  `MOVE WS-NEG TO WS-INT` where WS-NEG is PIC S9(5) holding -5 → target
  unsigned PIC 9(5) → abs → 5. Correct per COBOL.

## Files changed

- src/parser_cobol.rs - try_normalize_move guards removed + Variable branch
  unconditional
- src/translate_rust.rs - MoveScaled scale=0 trunc/round
- src/translate_python.rs - MoveScaled scale=0 trunc/round
- src/translate_cpp.rs - MoveScaled scale=0 trunc/round
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/float_literals/expected.txt - updated (breaking)
- tests/cobol/pic_integer_trunc/ - new fixture
- docs/M29_PIC_INTEGER_TRUNC.md - this document
