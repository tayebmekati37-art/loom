# M20 - COBOL PERFORM VARYING

Adds PERFORM VARYING (counted loop with counter variable) support to the
COBOL parser and all three translators (Rust, Python, C++).

## Syntax supported

    PERFORM VARYING <var> FROM <start> BY <step> UNTIL <left> <op> <right>
        <statements...>
    END-PERFORM

Example:

    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5
        COMPUTE WS-SUM = WS-SUM + WS-I
    END-PERFORM

The until condition is evaluated BEFORE each iteration; the loop runs while
the until condition is false (standard COBOL semantics).

## Parser changes

`src/parser_cobol.rs` - `parse_block_statement` now detects
`PERFORM VARYING ` lines before the existing bare `PERFORM` / `PERFORM UNTIL`
branch. Header parsing:

- `hdr_parts[2]` -> variable name (word after VARYING)
- `hdr_parts[4]` -> FROM expression (parsed via `parse_expression`)
- `hdr_parts[6]` -> BY expression
- `UNTIL` keyword located via case-insensitive search
- Three tokens after UNTIL -> `Condition { left, operator, right }`

Body collection reuses the recursive `parse_block_statement` (from M19), so
nested blocks inside a PERFORM VARYING body (IF, EVALUATE, another loop)
work.

Prior to M20, `PERFORM VARYING` fell through to `parse_statement` ->
`"perform"` arm -> `parts[1]` = `"VARYING"` -> returned
`Statement::Perform { name: Some("VARYING"), body: Vec::new() }`. The
generated code was broken (PERFORM of nonexistent paragraph "VARYING").

## Translator changes

All three translators emit a while loop with the loop counter init and
increment:

- **Rust**: `<var> = <from>; while !(<left> <op> <right>) { <body> <var> += <by>; }`
- **Python**: `<var> = <from>; while not (<left> <op> <right>): <body> <var> += <by>`
- **C++**: `<var> = <from>; while (!(<left> <op> <right>)) { <body> <var> += <by>; }`

Note: the loop variable is NOT re-declared - it must already exist from the
PIC variable declarations at the top of the function. Only assignment +
increment happen inside the loop scaffolding.

Condition left/right use each target's existing operand helper (`rust_operand`,
`py_operand`, `cpp_operand`) so numeric literals become f64 (Rust/C++) or
int (Python), and variable names become snake_case identifiers. Operator uses
the existing operator helper (so `=` becomes `==`, `<>` becomes `!=`).

## Verification

New fixture `tests/cobol/perform_varying/` computes 1 + 2 + 3 + 4 + 5 = 15
via a PERFORM VARYING loop. Expected output: `15`.

Tests:
- 2 new tests in `tests/cobol_pipeline.rs` (Rust + Python)
- 1 new test in `tests/cross_target_matrix.rs` (Rust + Python + C++)

Existing tests must stay green - parser change is additive (only
`PERFORM VARYING` lines take the new path; bare `PERFORM` and
`PERFORM UNTIL` unchanged).

## Known limitations

- **No AFTER clause**: COBOL `PERFORM VARYING I FROM 1 BY 1 UNTIL I > 5
  AFTER J FROM 1 BY 1 UNTIL J > 3` (multi-dimensional nested loop) is not
  supported. Only single-level VARYING.
- **No `TEST BEFORE` / `TEST AFTER` clauses**: COBOL supports `PERFORM ...
  WITH TEST AFTER UNTIL ...` to test the condition after the body. Only
  test-before semantics (default).
- **Variable must be pre-declared**: the loop variable must have a PIC
  declaration elsewhere in the WORKING-STORAGE SECTION. If it doesn't,
  Rust/C++ codegen will fail to compile (identifier not found), Python will
  create it dynamically but the .trim() check would still work because
  assignment creates the variable. Fixtures always pre-declare.
- **Header must be standard form**: exactly one space between tokens
  (`PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 5`). Extra whitespace
  or different ordering (e.g. `PERFORM VARYING WS-I UNTIL ... FROM ...`)
  will fail with a parse error.
- **`FROM` and `BY` values must be single tokens**: multi-token expressions
  like `FROM WS-A + 1` are not parsed (only `hdr_parts[4]` / `hdr_parts[6]`
  are used). Simple literals or single variable names work.
- **`UNTIL` condition must be `left op right`** (three tokens). Compound
  conditions like `UNTIL WS-I > 5 OR WS-J > 3` are not supported.
- **No `AFTER` / `VARYING` with `TIMES` form**: only FROM/BY/UNTIL.
- **`PERFORM UNTIL` has a pre-existing bug** (unrelated to M20, not fixed
  here): `parse_statement`'s `"perform"` arm for `PERFORM UNTIL <var> >
  <n>` hardcodes `operator: ">"` and `right: "0"`, dropping the actual
  comparison. Documented but out of M20 scope.
- **Empty body**: if no statements appear between header and END-PERFORM,
  the loop still runs (with just the increment). Rare in COBOL.
- **Variable type mismatch**: if the loop variable is declared as PIC X
  (Alpha/String), the while comparison in Rust/C++ will fail to compile
  (string vs f64 comparison). Python may TypeError. Fixtures use numeric PIC.

## Files changed

- `src/parser_cobol.rs` - PERFORM VARYING branch in `parse_block_statement`
- `src/translate_rust.rs` - PerformVarying arm
- `src/translate_python.rs` - PerformVarying arm
- `src/translate_cpp.rs` - PerformVarying arm
- `tests/cobol_pipeline.rs` - 2 new tests
- `tests/cross_target_matrix.rs` - 1 new test
- `tests/cobol/perform_varying/program.cob` - new fixture
- `tests/cobol/perform_varying/expected.txt` - expected output (15)
- `docs/M20_PERFORM_VARYING.md` - this document
