# M26 - PERFORM <para> UNTIL <cond>

Fixes a silent correctness bug: `PERFORM <name> UNTIL <cond>` was parsed as
`PERFORM <name>` and the UNTIL condition was silently dropped. It now produces
a proper conditional loop over the named paragraph body.

## Bug prior to M26

`PERFORM CALC UNTIL WS-I > 3` was parsed by the "perform" arm as:
- parts[1] = "CALC" (not "UNTIL") -> fell through to PERFORM <name> branch
- Emitted Statement::Perform { name: Some("CALC"), body: [] }
- resolve_performs resolved CALC body via PERFORM (single shot, not a loop)
- Result: CALC ran once, UNTIL was silently lost

## What changed

### IR (src/ir.rs)
Statement::PerformUntil gained a `name: Option<String>` field:

    PerformUntil {
        name: Option<String>,
        condition: Condition,
        body: Vec<Statement>,
    },

- Inline PERFORM UNTIL <cond> ... END-PERFORM -> name: None
- PERFORM <para> UNTIL <cond> -> name: Some(para), body resolved later

### Parser (src/parser_cobol.rs)

1. "perform" arm:
   - inline `PERFORM UNTIL <cond>` branch now emits name: None
   - NEW branch for `PERFORM <name> UNTIL <cond>` (5+ tokens, UNTIL somewhere
     after the name): emits PerformUntil { name: Some(para), condition, body: [] }
   - `PERFORM <name>` (no UNTIL) still produces Perform as before

2. parse_block_statement PERFORM UNTIL: emits name: None

3. resolve_performs PerformUntil arm: mirrors the Perform arm
   - if name is Some(n) and body is empty, look up paragraph n, inline its
     body into body, set name = None, and recurse into the inlined body

### Destructure updates (add `, ..`)
Adding a field breaks exhaustive matches that destructure condition+body
without a wildcard. Patched: interpreter.rs, main.rs, translate_rust.rs,
translate_python.rs, translate_cpp.rs, ssa.rs (2 sites).

### Construction sites updated (name: None)
- lowering.rs (AstStatement -> Statement::PerformUntil)
- parser_cobol.rs (inline + block form constructions)

## Verification

Fixture tests/cobol/perform_para_until/:

    MOVE 1 TO WS-I
    PERFORM CALC UNTIL WS-I > 3
    DISPLAY 'DONE'
    STOP RUN.

    CALC.
        DISPLAY WS-I
        ADD 1 TO WS-I

Expected: 1 / 2 / 3 / DONE

Traces:
- PERFORM CALC UNTIL WS-I > 3 -> PerformUntil { name: Some("CALC"),
  condition: { WS-I, >, 3 }, body: [] }
- resolve_performs resolves CALC -> body: [DISPLAY WS-I, ADD 1 TO WS-I],
  name = None
- Rust: `while !(WS_I > 3.0) { println!("{}", WS_I); WS_I += 1.0; }`
- Python: `while not (WS_I > 3): print(WS_I); WS_I += 1`
- C++: `while (!(WS_I > 3.0)) { std::cout << WS_I << std::endl; WS_I += 1.0; }`

2 new tests in tests/cobol_pipeline.rs, 1 in cross_target_matrix.rs.

## Known limitations

- No TEST AFTER: `PERFORM <para> WITH TEST AFTER UNTIL <cond>` not supported.
- No compound conditions after UNTIL (still requires 3 tokens: left op right).
- PERFORM <para> UNTIL where para name contains UNTIL as substring - the
  detection uses `eq_ignore_ascii_case("until")` so a paragraph literally
  named "UNTIL" would confuse it. Extremely unlikely.
- Inline PERFORM UNTIL <cond> where <cond> itself contains UNTIL keyword -
  not possible (3-token condition).
- Behavior for PERFORM <name> UNTIL <cond> when <name> has no matching
  paragraph: resolve_performs leaves name: Some(...), body: []. Translators
  emit a while loop with no body - potential infinite loop if condition
  never becomes true. This is same as PERFORM <name> with no matching para.
- PERFORM <name> UNTIL <cond> where the paragraph body modifies the loop
  variable indirectly through CALL - not evaluated (CALL is a no-op).
- No VARYING form of PERFORM <para> UNTIL - that would be PERFORM VARYING.

## Files changed

- src/ir.rs - PerformUntil.name field
- src/lowering.rs - name: None
- src/parser_cobol.rs - perform arm + parse_block_statement + resolve_performs
- src/translate_rust.rs - destructure + ..
- src/translate_python.rs - destructure + ..
- src/translate_cpp.rs - destructure + ..
- src/interpreter.rs - destructure + ..
- src/main.rs - destructure + ..
- src/ssa.rs - destructure + .. (2 sites)
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/perform_para_until/ - fixture
- docs/M26_PERFORM_PARA_UNTIL.md - this document
