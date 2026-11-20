# M4 Supported Subset (RPG + PL/I)

## Validated end-to-end

| Fixture | Constructs | Output |
|---|---|---|
| tests/rpg/hello  | DSPLY '<lit>' (2+ words)         | HELLO WORLD |
| tests/rpg/two    | Two DSPLY lines                  | FIRST VALUE / SECOND VAL |
| tests/rpg/vars   | MOVE n TO X; DSPLY X             | 100 |
| tests/rpg/arith  | MOVE n TO X; ADD m TO X; DSPLY X | 15 |
| tests/pli/hello  | PUT SKIP LIST (<ident>)          | HELLO |
| tests/pli/number | PUT SKIP LIST (<int>)            | 42 |
| tests/pli/vars   | X = n; PUT SKIP LIST (X)         | 100 |
| tests/pli/arith  | X = n; X = X + m; PUT (X)        | 15 |

## Supported subset

- Statement::Display with Literal::String, Literal::Int, or variable reference
- Statement::Move with Source::Literal or Source::Variable
- Statement::Add (declares target variable if new; emits 'X += N.0;')

## Variable handling

- Every MOVE/ADD/assignment target is registered as VariableDefinition { PicType::Numeric }.
- translate_function_with_vars emits 'let mut NAME: f64 = 0.0;' at the top.
- DISPLAY / PUT SKIP LIST with a bare identifier previously declared emits a variable reference; otherwise treated as literal text.
- Declaration-order-sensitive.

## Known parser quirks

- RPG: DSPLY <var> requires 2 tokens; DSPLY '<lit>' requires 3+ tokens.
- PL/I: PUT SKIP LIST(...) must have a space before the opening paren.

## Not validated

- Real RPG or PL/I runtime (no interpreter available).
- Complex expressions: 'X = Y + Z' falls back to Add ignoring Y; only 'X = X + N' or 'X = N' produce correct results.
- RPG IF, MULT, DIV ignored.
- PLI DCL declarations, DO/END, structured IF, CALL.

## Deferred

- M5: Python and C++ targets.
- M7: interpreter variable lookup.

## Reproduce

    cargo test --test multi_lang_pipeline

All 8 tests should pass.
