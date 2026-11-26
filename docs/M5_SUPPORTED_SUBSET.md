# M5 Supported Subset (Python + C++)

## M5.6 (this commit): C++ IF control flow

| Fixture | Constructs | Output |
|---|---|---|
| tests/cpp/if_equals | PIC + MOVE + IF X = 10 + DISPLAY | TEN |

translate_cpp now emits C++ conditionals:
    if (WS_COUNT == 10.0) {
        std::cout << "TEN" << std::endl;
    }

Operators rewritten via cpp_operator (= to ==, <> to !=). Numeric
operands gain .0 suffix via cpp_operand (all numeric PIC types
map to double in C++). Identifiers sanitized via cpp_ident.
ELSE branch supported in code but no fixture exercises it yet.

This closes M5: all four source languages (COBOL, RPG, PL/I)
and all three targets (Rust, Python, C++) support the same
literal/vars/arith/IF subset, validated end-to-end.

Not yet covered: PERFORM, string literals in conditions,
operators <, >, <=, >=. Deferred to M6+.

## M5.5 (previous): C++ variables + arithmetic

| Fixture | Constructs | Output |
|---|---|---|
| tests/cpp/vars  | PIC + MOVE 100 + DISPLAY var | 100 |
| tests/cpp/arith | PIC + MOVE 10 + ADD 5 + DISPLAY var | 15 |

translate_cpp now handles Statement::Move (Source::Literal,
Source::LiteralString, or Source::Variable) and Statement::Add.
Numeric literals emitted with .0 suffix (double). Identifiers
sanitized via cpp_ident (hyphens to underscores).

Test helper translate_cobol_to_cpp_with_vars uses
parse_program_with_unsupported + translate_with_vars so PIC
declarations become C++ local variables.

Not yet covered: IF/ELSE, PERFORM. Deferred to M5.6+.

## M5.4 (previous): C++ target — literal DISPLAY + STOP RUN

| Fixture | Constructs | Output |
|---|---|---|
| tests/cpp/hello | DISPLAY '<lit>' + STOP RUN | HELLO |
| tests/cpp/two   | Two DISPLAY + STOP RUN     | FIRST VALUE / SECOND VAL |

translate_cpp is a new backend (src/translate_cpp.rs). First version
handles literal DISPLAY and STOP RUN, emitting C++17: an #include
<iostream>, #include <string>, then void translated_func() with
std::cout for each DISPLAY and return; for STOP RUN.

Validated by compiling with g++ -std=c++17 and comparing runtime
stdout to expected.txt. The CLI route -t cpp now emits this.

Not yet covered: variables, arithmetic, IF/ELSE, PERFORM.
Deferred to M5.5+.

## M5.3 (previous): IF control flow for Rust and Python

Both `translate_rust` and `translate_python` now emit valid conditionals.
Operators `=` -> `==`, `<>` -> `!=`. Identifiers sanitized via
`rust_ident` / `python_ident`. Numeric operands gain `.0` suffix in Rust
(all numeric PIC types map to f64); Python keeps integers as integers.

New fixtures: `tests/cobol/if_equals/` -> TEN (Rust), `tests/python/if_equals/` -> TEN (Python).
## M5.2 (previous): Python variables + arithmetic

| Fixture | Constructs | Output |
|---|---|---|
| tests/python/hello  | DISPLAY '<lit>' + STOP RUN         | HELLO |
| tests/python/two    | Two DISPLAY + STOP RUN             | FIRST VALUE / SECOND VAL |
| tests/python/vars   | PIC + MOVE 100 + DISPLAY var       | 100 |
| tests/python/arith  | PIC + MOVE 10 + ADD 5 + DISPLAY    | 15 |

Source for all fixtures is COBOL. Python output validated by running
python on generated code and comparing stdout.

## Python translator coverage (M5.2)

- Statement::Display with Literal::String -> print("...")
- Statement::Display with Literal::Int -> print(N)
- Statement::Display with variable: Some(X) -> print(X)
- Statement::Move: Literal -> X = N; LiteralString -> X = "..."; Variable -> X = Y
- Statement::Add -> X += N
- Statement::StopRun -> return
- Statement::NoOp -> (omitted)
- Everything else -> # unsupported statement comment

## Design notes

- Python numeric defaults are integer (0), not float, so print(0) shows '0'
  rather than '0.0'. This matches COBOL fixture expectations.
- translate_python::translate_with_vars wired into main.rs for both
  Translate and Validate commands. translate (without vars) preserved
  for the M5.1 tests.
- Python identifiers use underscores (WS-AMOUNT -> WS_AMOUNT).

## Environment

- python 3.12.4 (callable as `python` and `py`; python3 is MS Store stub)
- g++ 13.2.0 (MinGW)

## Not validated

- Real COBOL interpreter for source-behavior comparison (as with M3/M4).
- Python control flow (If, PerformUntil) -> deferred to M5.3.
- C++ target -> deferred to M5.4+.

## Reproduce

    cargo test --test python_pipeline

All 6 tests should pass (4 from M5.1 plus 2 new from M5.2).