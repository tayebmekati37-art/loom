# M4 Supported Subset (RPG + PL/I)

## Validated end-to-end (M4.1)

| Fixture | Constructs | Output |
|---|---|---|
| tests/rpg/hello  | DSPLY '<lit>' (2+ words)   | HELLO WORLD |
| tests/rpg/two    | Two DSPLY lines            | FIRST VALUE / SECOND VAL |
| tests/pli/hello  | PUT SKIP LIST (<ident>)    | HELLO |
| tests/pli/number | PUT SKIP LIST (<int>)      | 42 |

## Parser quirks M4.1 relies on

- **RPG**: requires at least 3 whitespace-separated tokens per line. DSPLY '<single-word>' (2 tokens) is skipped. DSPLY '<two-word>' (3 tokens) works.
- **PL/I**: PUT SKIP LIST(...) must have a space before the opening paren, because the parser checks 	okens[2] == 'LIST'. PUT SKIP LIST (X) works; PUT SKIP LIST(X) is ignored with a stderr note.

## Not validated

- Real RPG or PL/I runtime comparison (no interpreter available).
- Variables / arithmetic / variable-display: neither parser emits VariableDefinition, so MOVE and ADD produce no declarations; only literal DISPLAY compiles.
- RPG IF, MULT, DIV: ignored (MULT/DIV emit '# ... not implemented' comments).
- PL/I declarations (DCL), DO/END, structured IF, CALL.
- RPG fixed-format columns, indicators, C-column stacking, control levels.

## Deferred

- M4.2: variables, arithmetic, variable-display (requires parser changes to emit VariableDefinition).
- M5: Python and C++ targets.
- M7: interpreter variable lookup.

## Reproduce

    cargo test --test multi_lang_pipeline

All 4 tests should pass.
