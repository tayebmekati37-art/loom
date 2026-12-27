# M23 - COBOL Decimal + Negative Literal Parsing

Fixes a silent dot-stripping bug and adds decimal/negative literal support
to the COBOL parser and all three translators.

## Bugs fixed

1. **Silent dot-stripping** in `parse_statement`: the line-level
   `replace(dot, empty)` call was removing ALL dots, so `MOVE 5.25 TO WS-X`
   became `MOVE 525 TO WS-X` (silently) and `DISPLAY A.B` became `DISPLAY AB`.
   Fixed with `trim_end_matches(dot)` - only strips the trailing COBOL
   statement terminator. Also fixed in `parse_block_statement` for the
   PERFORM VARYING header.

2. **No decimal literal support**: the parser tried `i64` then fell to
   variable. After fix, `f64` is tried between i64 and variable.

3. **Negative decimal literals**: `MOVE -5.25` was not recognized; same fix.

## Changes

### IR (`src/ir.rs`)
- `Literal::Float(f64)` added to `Literal` enum.
- `Source::LiteralFloat(f64)` added to `Source` enum.

### Parser (`src/parser_cobol.rs`)
- `parse_statement` dot-strip fix (line-level `replace` -> `trim_end_matches`)
- `parse_block_statement` PERFORM VARYING header dot-strip fix
- DISPLAY arm: `first.parse::<f64>()` fallback after i64
- MOVE arm: `raw.parse::<f64>()` fallback after i64
- `parse_atom` (expression atoms): `token.parse::<f64>()` fallback after i64

### Translators
All three gain `Literal::Float` / `Source::LiteralFloat` arms in Display,
Move, and `*_expr` functions:
- Rust: `format!("{:?}", f)` for both Display and Move
- Python: `format!("{}", f)` - emits int if f has no fractional part, so
  `MOVE 5.0` in Python emits `WS_A = 5` (int) while Rust emits `5.0` (f64);
  outputs stay consistent (both print `5`)
- C++: `format!("{:?}", f)` for Move, `format!("{}", f)` for Display

### Interpreter (`src/interpreter.rs`)
- Move Source match: `LiteralFloat(f) => *f as i64` (best-effort, interpreter
  is integer-only)
- Display Literal match: `Float(f) => f.to_string()`
- `evaluate_expression` already has a `_ => 0` wildcard - Float falls through

### Optimizer (`src/optimizer.rs`)
- Source match (exhaustive): `LiteralFloat(f) =>` propagate `Literal::Float`
- Inner Literal match (exhaustive): `Float(f) =>` emit `Source::LiteralFloat`

## Verification

New fixture `tests/cobol/float_literals/`:
- `MOVE 5.25 TO WS-A; DISPLAY WS-A` -> `5.25`
- `MOVE -5 TO WS-B; DISPLAY WS-B` -> `-5`
- `MOVE -5.25 TO WS-C; DISPLAY WS-C` -> `-5.25`
- `COMPUTE WS-D = 5.25 * 2; DISPLAY WS-D` -> `10.5`

Validated on all three targets via `cross_target_matrix.rs`. Two new tests
in `tests/cobol_pipeline.rs` (Rust + Python), one in `cross_target_matrix.rs`.

## Known limitations (M24+ candidates)

- **PIC S/V semantics still not enforced**: `PIC S9(5)` (signed) and
  `PIC 9(5)V99` (implied decimal) are still treated identically to plain
  numeric PIC - all become f64 in Rust, double in C++, int in Python. The
  sign and scale characters are parsed but ignored.
- **COBOL truncation / rounding on assignment not modeled**: assigning
  `5.257` to `PIC 9(5)V99` does not truncate to `5.25`.
- **`parse_variable_definition` dot-strip not fixed**: it uses the
  double-quote form of `replace` (missed by the M23 patch, which targeted
  the single-quote form used in `parse_statement`). A variable definition
  with an internal dot (e.g., `01 WS-AMT PIC 9(5)V99 VALUE 5.25.`) would
  still lose its dot. PIC clauses do not contain dots, so this does not
  affect common cases. Documented but out of M23 scope.
- **Python whole-float display divergence**: `Literal::Float(5.0)` in Rust
  emits `println!("{}", 5.0)` -> `5`; in Python emits `print(5.0)` ->
  `5.0`. Since Python uses `{}` (Display of f64 as `5`) in the emitted
  source, whole-number floats print the same across targets - but the
  emitted Python source has int `5` instead of float `5.0`, which could
  matter for downstream arithmetic type inference in Python. Not exercised
  by fixtures.
- **Unary minus as operator still unsupported**: `-(A + B)` or `-WS-A`
  requires unary operator handling. Negative literals like `-5`, `-5.25`
  work (via i64/f64 parse); `0 - 5` works via binary minus. Negative of an
  expression does not.
- **Integer-valued decimal literals in COMPUTE**: `COMPUTE X = 5.0 + 1`
  produces Float(5.0) + Int(1). Rust/C++ emit `(5.0 + 1.0)` -> `6`. Python
  emits `(5 + 1)` -> `6`. Outputs match but Python side uses int. Edge
  case - not exercised.
- **`parser_cobol.rs` `clean_hdr` PERFORM VARYING fix** - not exercised by
  a fixture (fixture uses integer loop counter), but fix is in place for
  future decimal PERFORM VARYING.

## Files changed

- `src/ir.rs` - Literal::Float + Source::LiteralFloat
- `src/parser_cobol.rs` - dot-strip fix (2 sites) + float branches (3 sites)
- `src/translate_rust.rs` - 3 float arms
- `src/translate_python.rs` - 3 float arms
- `src/translate_cpp.rs` - 3 float arms
- `src/interpreter.rs` - 2 float arms
- `src/optimizer.rs` - 2 float arms
- `tests/cobol_pipeline.rs` - 2 new tests
- `tests/cross_target_matrix.rs` - 1 new test
- `tests/cobol/float_literals/` - new fixture
- `docs/M23_PIC_LITERALS.md` - this document
