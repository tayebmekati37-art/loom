# M22 - COBOL STRING / UNSTRING

Adds STRING (concatenation) and UNSTRING (comma-delimited split) to the
COBOL parser and all three translators (Rust, Python, C++).

## Syntax supported

### STRING

    STRING <source1> <source2> ... INTO <target>

- Sources: variable names or quoted string literals.
- Optional DELIMITED BY SIZE clauses are skipped.
- Any other DELIMITED BY clause bails with a clear error.

### UNSTRING

    UNSTRING <source> DELIMITED BY ',' INTO <t1> <t2> ...

- Comma delimiter only (DELIMITED BY ','). Other delimiters bail.

## Verification

Fixtures: string_op (JOHN + " " + DOE -> "JOHN DOE"), unstring_op
(ONE,TWO,THREE split into 3 variables).

4 new tests in tests/cobol_pipeline.rs, 2 in tests/cross_target_matrix.rs.

## Known limitations

- UNSTRING delimiter is comma only.
- STRING DELIMITED BY non-SIZE bails.
- No WITH POINTER / ON OVERFLOW / END-STRING / END-UNSTRING.
- Type requirements: STRING/UNSTRING variables must be PIC X.
- _parts name collision risk in generated Rust if user code has _parts.

## Files changed

- src/parser_cobol.rs - tokenize_cobol + string/unstring arms
- src/translate_rust.rs - String/Unstring arms + rust_string_source
- src/translate_python.rs - String/Unstring arms + py_string_source
- src/translate_cpp.rs - String/Unstring arms + cpp_string_source + <sstream>
- tests/cobol_pipeline.rs - 4 new tests
- tests/cross_target_matrix.rs - 2 new tests
- tests/cobol/string_op/, tests/cobol/unstring_op/ - fixtures
