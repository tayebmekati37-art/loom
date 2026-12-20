# M16 - COBOL Arithmetic (COMPUTE + ADD/SUBTRACT/MULTIPLY/DIVIDE)

Extends the COBOL -> Rust, COBOL -> Python, and COBOL -> C++ pipelines
with arithmetic. Also fixes a pre-existing gap in the Python and C++
translators: Statement::Perform was not handled, so any COBOL program
with PERFORM (including the M14 payroll fixture) produced empty output on
those targets. The cross-target payroll test now passes for all three
targets (Rust, Python, C++).

## Supported (verified by fixtures)

### COMPUTE
- COMPUTE <target> = <expr> where <expr> uses + - * /.
- Operands: integer literals and variable names.
- Fixture: tests/cobol/compute/ (expects 30).
- Rust: target = (<left> <op> <right>); (f64 arithmetic).
- Python: target = (<left> <op> <right>) (int/float per Python 3).
- C++: target = (<left> <op> <right>); (double arithmetic).

### Arithmetic verbs
- ADD <value> TO <target> -> target += value
- SUBTRACT <value> FROM <target> -> target -= value
- MULTIPLY <value> BY <target> -> target *= value
- DIVIDE <value> INTO <target> -> target /= value
- Fixture: tests/cobol/arith_verbs/ (expects 5.5).

### PERFORM (Python + C++ targets)
- Previously the Python and C++ translators emitted "# unsupported
  statement" / "// unsupported statement" for Statement::Perform, so any
  program using PERFORM produced no output on those targets. Now the
  resolved body is translated inline, matching the Rust translator.

## Targets
- Rust: rust_expr / rust_operand emit f64 arithmetic.
- Python: py_expr / py_operand emit int (defaults) or float (division).
- C++: cpp_expr / cpp_operand emit double arithmetic.
- All three targets validated end-to-end via cross_target_matrix.rs
  (rustc-compile-and-run, python program.py, g++ -std=c++17 compile-and-run).

## Tests flipped from M6.1 negative_cases.rs
- subtract_bails -> subtract_parses (SUBTRACT now parses).
- multiply_bails -> multiply_parses (MULTIPLY now parses).
- divide_bails -> divide_parses (DIVIDE now parses).
- compute_parses_but_translator_emits_comment ->
  compute_parses_and_translates_to_assignment (COMPUTE now emits code, not
  a comment).

## Known limitations
- Associativity: parse_expression recurses right; a - b - c parses as
  a - (b - c) (wrong for - and /). Left-associative precedence is not
  implemented.
- No parentheses in expressions.
- Numeric type divergence: Rust uses f64 uniformly; Python uses int for
  default variables and promotes to float on /; C++ uses double. Tested
  fixtures avoid integer-display divergence.
- No ROUNDED, ON SIZE ERROR, GIVING, or multi-target verb forms.
- ADD still requires an integer literal operand (per existing parser);
  a variable operand would need an IR change to Statement::Add.value.

## Verification
- 4 new tests in tests/cobol_pipeline.rs (compute + arith_verbs x Rust + Python).
- 2 new tests in tests/cross_target_matrix.rs (compute + arith_verbs across
  Rust, Python, C++).
- Pre-existing payroll_equivalent_across_targets now passes for all three
  targets (Python Perform added, C++ Perform added).
- 4 M6.1 negative_cases.rs tests flipped to reflect M16 (subtract/multiply/
  divide now parse; compute now translates to assignment).
- All existing COBOL fixtures (hello, pic, perform, if_equals, string_move,
  payroll) remain green.
- Existing 25 lib tests remain green.
