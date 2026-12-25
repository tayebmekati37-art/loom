# M21 - COBOL PERFORM UNTIL (condition fix)

Fixes the PERFORM UNTIL condition parser and adds Python + C++ translator
support.

## Bug fixed

Prior to M21, parse_statement "perform" arm hardcoded the condition:

    PERFORM UNTIL WS-I > 3

was parsed as Condition { left: "WS-I", operator: ">", right: "0" } - the
> 3 was silently dropped and replaced with > 0. Generated code was
while !(WS_I > 0.0) - wrong loop count.

Fix in src/parser_cobol.rs:

    PERFORM UNTIL WS-I > 3

now parses as Condition { left: "WS-I", operator: ">", right: "3" }.
Requires exactly 3 tokens after UNTIL (left op right); compound or malformed
conditions bail with a clear error.

## Translator changes

### Rust (src/translate_rust.rs)

Previously the PerformUntil arm emitted condition.left, condition.operator,
condition.right verbatim - hyphens stayed hyphens (Rust would parse WS-I > 3
as subtraction), numeric literals had no .0 (type mismatch with f64). Now
uses rust_operand and rust_operator helpers.

### Python (src/translate_python.rs)

New PerformUntil arm (previously fell to "# unsupported statement"):

    while not (<lhs> <op> <rhs>):
        <body>

### C++ (src/translate_cpp.rs)

New PerformUntil arm (previously fell to "// unsupported statement"):

    while (!(<lhs> <op> <rhs>)) {
        <body>
    }

## Verification

New fixture tests/cobol/perform_until/:

    MOVE 1 TO WS-I
    PERFORM UNTIL WS-I > 3
        DISPLAY WS-I
        ADD 1 TO WS-I
    END-PERFORM

Expected output: 1 / 2 / 3 (one per line).

- 2 new tests in tests/cobol_pipeline.rs (Rust + Python)
- 1 new test in tests/cross_target_matrix.rs (Rust + Python + C++)

## Known limitations

- Compound conditions: PERFORM UNTIL WS-I > 3 OR WS-J > 5 not supported
  (needs exactly 3 tokens after UNTIL).
- PERFORM <para> UNTIL <cond> (named paragraph with UNTIL) not supported -
  parser only handles inline block form PERFORM UNTIL <cond> ... END-PERFORM.
- Same limitations as IF for conditions: no AND / OR / NOT keywords, no
  parentheses in conditions.
- No TEST AFTER: PERFORM WITH TEST AFTER UNTIL not supported.
- String comparisons use f64/String mismatched semantics (same as IF).

## Files changed

- src/parser_cobol.rs - parse_statement "perform" arm condition fix
- src/translate_rust.rs - PerformUntil uses operand helpers
- src/translate_python.rs - new PerformUntil arm
- src/translate_cpp.rs - new PerformUntil arm
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/perform_until/program.cob - fixture
- tests/cobol/perform_until/expected.txt - expected (1, 2, 3)
- docs/M21_PERFORM_UNTIL.md - this document
