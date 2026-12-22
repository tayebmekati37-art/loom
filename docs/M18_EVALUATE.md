# M18 - COBOL EVALUATE

Adds EVALUATE (COBOL switch/case) support to the COBOL parser and all three
translators (Rust, Python, C++).

## Syntax supported

    EVALUATE <value>
        WHEN <cond1>
            <statements...>
        WHEN <cond2>
            <statements...>
        WHEN OTHER
            <statements...>
    END-EVALUATE

- `<value>`: a single variable name (or literal, though literals are unusual).
- Each `WHEN <cond>` starts a clause; `WHEN OTHER` is the fallback.
- Body statements can be on the same line as WHEN, or on following lines:
  `WHEN 1 DISPLAY 'ONE'` (single-line) or `WHEN 1` then `DISPLAY 'ONE'` (multi-line).
- `<cond>` can be a numeric literal (1, 2, ...) or a quoted string ('ONE').
  Quotes are stripped; the comparison uses the numeric value if the condition
  parses as f64, otherwise the string value.

## Parser changes

`src/parser_cobol.rs`: added a block collector analogous to the existing IF
collector. When the main loop sees `EVALUATE <value>`, it scans subsequent
lines until `END-EVALUATE` (or `END-EVALUATE.`), grouping lines into
`WhenClause` entries based on `WHEN` boundaries.

`WHEN OTHER` is stored as `condition = "__OTHER__"` (sentinel string — no
real COBOL value is empty, so this cannot collide with a legitimate WHEN).

IR: no changes - `Statement::Evaluate { value, when_clauses }` and
`WhenClause { condition, body }` already existed in `src/ir.rs`.

## Translator changes

All three translators emit if/elif/else chains (uniform, avoids per-target
type-dispatch complexity):

- **Rust** (`src/translate_rust.rs`): `if WS_GRADE == 1.0 { ... } else if
  WS_GRADE == 2.0 { ... } else { ... }`. Numeric conditions compare as f64;
  string conditions compare as String (via `{:?}`).
- **Python** (`src/translate_python.rs`): `if WS_GRADE == 1.0: ... elif ... else: ...`.
- **C++** (`src/translate_cpp.rs`): `if (WS_GRADE == 1.0) { ... } else if ... else { ... }`.

The `__OTHER__` clause becomes the final `else` branch (or `if true`/`if True`
if it's the only clause).

## Verification

Fixture `tests/cobol/evaluate/` runs three EVALUATEs covering all three outcomes:
- MOVE 1 -> EVALUATE -> WHEN 1 matches -> prints `ONE`
- MOVE 2 -> EVALUATE -> WHEN 2 matches -> prints `TWO`
- MOVE 3 -> EVALUATE -> no WHEN matches -> WHEN OTHER -> prints `OTHER`

Expected output: `ONE\\nTWO\\nOTHER`.

Validated across all three targets:
- 2 new tests in `tests/cobol_pipeline.rs` (Rust, Python)
- 1 new test in `tests/cross_target_matrix.rs` (Rust + Python + C++)

## Known limitations

- **Nested EVALUATE**: EVALUATE inside an IF or PERFORM block is not handled
  (the IF/PERFORM body collector calls `parse_statement`, which does not
  know about EVALUATE). Top-level EVALUATE only.
- **No EVALUATE TRUE / EVALUATE ALSO** forms - single-value only.
- **No `WHEN a THRU b` range clauses** - single value per WHEN only.
- **No `WHEN a OR b`** - one condition per WHEN.
- **No `WHEN a AND b`** - AND-clauses unsupported.
- **Type mismatch silent**: if the EVALUATE value is a String but the WHEN
  condition is numeric (or vice versa), Rust/C++ codegen will fail to compile
  (surfaced as build failure); Python silently produces False for the match
  (documented risk, not exercised by fixtures).
- **Numeric vs string comparison**: if a numeric PIC var evaluates to a value
  whose `.to_string()` has a decimal point that doesn't match the WHEN
  literal (e.g., 2.5 vs "2"), no match. Fixtures use integer PICs and integer
  WHEN values, so this doesn't arise. Non-integer WHEN conditions with
  non-integer values are a future concern.
- **`WHEN OTHERWISE`** would be caught by `starts_with("WHEN OTHER")` — not a
  valid COBOL keyword, not a real concern.
- **Infinite WHEN chains** (thousands of clauses) not performance-tested.
- **COBOL `WHEN 'N'`** with quotes: parser strips quotes, storing `N`; C++/Rust
  compare as string. Works, but the quotes are COBOL-style not code-style;
  translators re-quote via `{:?}`.

## Files changed

- `src/parser_cobol.rs` - EVALUATE block collector (main loop, else-if branch)
- `src/translate_rust.rs` - Evaluate arm (if/else-if/else chain)
- `src/translate_python.rs` - Evaluate arm
- `src/translate_cpp.rs` - Evaluate arm
- `tests/cobol_pipeline.rs` - 2 new tests
- `tests/cross_target_matrix.rs` - 1 new test
- `tests/cobol/evaluate/program.cob` - new fixture
- `tests/cobol/evaluate/expected.txt` - expected output
