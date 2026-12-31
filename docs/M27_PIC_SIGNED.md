# M27 - PIC S sign extraction + abs for unsigned targets

Extracts the S (sign) flag from PIC clauses and enforces COBOL abs-value
rule: assigning a negative value to an unsigned PIC field yields the
absolute value.

## Changes

### IR
- PicType::Numeric { signed: bool }
- PicType::Decimal { scale: u32, signed: bool }
- Statement::MoveScaled gains signed: bool

### Parser (src/parser_cobol.rs)
- New extract_signed(pic_text) -> bool - scans for S char
- lookup_scale -> lookup_pic_info returning Option<(u32, bool)>
- try_normalize_move rewritten: abs for unsigned, truncate/round for scale>0,
  equality check to avoid spurious rewrites, MoveScaled only for scale>0
  or unsigned variable sources

### Other parsers
- parser_pli, parser_rpg, pic_parser: Numeric { signed: false },
  Decimal { scale: 0, signed: false }

### Translators
MoveScaled arm: if !signed wraps source in abs; if scale == 0 emits plain
abs; else factor math on abs_expr.

## Fixture update (BREAKING)

tests/cobol/float_literals/expected.txt changed: -5 -> 5 and -5.25 -> 5.25.
M23 had MOVE -5 TO unsigned field expecting -5, which was wrong per COBOL
semantics. M27 fixes.

## Verification

New fixture tests/cobol/pic_signed/:
- MOVE -5.375 TO WS-RAW (PIC S9(5)V999) -> -5.375
- MOVE WS-RAW TO WS-S (PIC S9(5)V99) -> -5.37
- MOVE WS-RAW TO WS-U (PIC 9(5)V99) -> 5.37 (abs+trunc)
- MOVE -5 TO WS-U-INT (PIC 9(5)) -> 5
- MOVE WS-RAW TO WS-ROUND-S ROUNDED -> -5.38
- MOVE WS-RAW TO WS-ROUND-U ROUNDED -> 5.38 (abs+round)

2 new tests in cobol_pipeline.rs, 1 in cross_target_matrix.rs.

## Known limitations

- No truncation for scale=0 Numeric targets (MOVE 5.25 TO PIC 9(5) still 5.25)
- No PIC S on PackedDecimal
- Interpreter/SSA/optimizer wildcard-skip MoveScaled/MoveRounded
- No ON SIZE ERROR
