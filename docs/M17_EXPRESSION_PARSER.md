# M17 - COBOL Expression Parser (precedence, left-associativity, parentheses)

Rewrites parse_expression from single-pass right-recursive to recursive
descent with two precedence levels:

- parse_add_sub: left-associative +/- over parse_mul_div
- parse_mul_div: left-associative */ over parse_atom
- parse_atom: parentheses, integer literals, variables
- expand_parens: splits glued parens in whitespace-split tokens

## Bugs fixed

1. Right-associativity (wrong for - and /): 10 - 3 - 2 parsed as 9, now 5.
2. No operator precedence: 2 * 3 + 4 parsed as 14, now 10.
3. No parentheses: (2 + 3) * 4 was nonsense, now 20.

## Grammar

    expr     := add_sub
    add_sub  := mul_div ( ( "+" | "-" ) mul_div )*   # left-assoc
    mul_div  := atom    ( ( "*" | "/" ) atom )*      # left-assoc
    atom     := "(" expr ")" | integer | variable

## Verification

New fixture tests/cobol/expr_rules/ (4 COMPUTE + DISPLAY, expects 5/9/10/20):
- COMPUTE WS-X = 10 - 3 - 2      -> 5  (left-assoc)
- COMPUTE WS-Y = 10 - 3 + 2      -> 9  (left-assoc, mixed)
- COMPUTE WS-Z = 2 * 3 + 4       -> 10 (precedence)
- COMPUTE WS-W = (2 + 3) * 4     -> 20 (parens)

All three targets validated via cross_target_matrix.rs (Rust, Python, C++).
Two new tests in tests/cobol_pipeline.rs, one in tests/cross_target_matrix.rs.

## Test harness fix

compile_and_run and run_python in tests/cobol_pipeline.rs now normalize
CRLF -> LF on stdout before trimming, so tests are line-ending agnostic
regardless of fixture file encoding or platform newline convention.
Previously a multi-line fixture on Windows could fail Rust tests (Rust
println emits LF when piped) while Python tests passed (Python emits CRLF
in text mode). The M17 expr_rules fixture is the first multi-line expected
output to surface this.

## Known limitations

- Unary minus not supported (COBOL uses 0 - 5 or signed PIC).
- No MOD, **, or REM operators.
- No nested function calls (FUNCTION ABS(...)).
- COBOL PIC truncation/rounding semantics not modeled - Rust f64,
  Python int/float, C++ double.
- ROUNDED, ON SIZE ERROR, GIVING still unsupported (also M16).
