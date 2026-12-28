# M24 - PIC V (implied decimal scale) + truncation on MOVE

Extracts the V-scale from PIC clauses and truncates float literals in
MOVE statements to match COBOL default behavior (truncate, not round).

## Behavior

PIC 9(5)V99 means: 5 integer digits, implied decimal, 2 decimal digits.
The actual stored value has no decimal point in COBOL (it is 7 digits).
When Loom emits f64 code, the scale informs truncation on assignment:

- MOVE 5.257 TO WS-AMOUNT -> WS-AMOUNT = 5.25 (truncated to 2 decimals)
- MOVE 100 TO WS-AMOUNT -> WS-AMOUNT = 100.00 (Int source, no truncation)
- MOVE 5.25 TO WS-AMOUNT -> WS-AMOUNT = 5.25 (already at scale)

## Changes

### IR (src/ir.rs)
- PicType::Decimal became PicType::Decimal { scale: u32 }.
  scale is the number of implied decimal digits (from V in PIC text).
  Match sites use PicType::Alpha / _ wildcard so no other match arms
  required changes.

### Parser (src/parser_cobol.rs)
- New extract_scale(pic_text): scans PIC string for V followed by digits
  or 9(n) notation. Returns 0 if no V.
- parse_variable_definition now emits PicType::Decimal { scale: extract_scale }.
- New lookup_scale(variables, name) - finds a variable and returns its
  scale if it is a Decimal-type PIC.
- New truncate_float(f, scale) - truncates f64 toward zero to scale digits
  (via multiply / trunc / divide, matching COBOL default).
- New truncate_moves(stmts, variables) - recursive post-pass over statements.
  For each Move with a LiteralFloat source and a target that has
  PicType::Decimal { scale } with scale > 0, replaces the source with a
  truncated value. Recurses through If, Perform, PerformUntil, PerformVarying,
  For, Evaluate.
- Called as truncate_moves(&mut main_statements, &variables) right after
  resolve_performs in parse_program_with_unsupported (paragraphs are inlined
  by then, so all Move statements are reachable).

### src/pic_parser.rs
- The bare PicType::Decimal construction in pic_parser.rs became
  PicType::Decimal { scale: 0 }. pic_parser does not extract scale yet;
  that is M25+ if pic_parser is used for COBOL-adjacent sources.

## Verification

New fixture tests/cobol/pic_scale/:
- MOVE 5.257 TO WS-AMOUNT (PIC 9(5)V99) -> 5.25
- MOVE 100 TO WS-AMOUNT -> 100

Validated on all three targets (Rust, Python, C++).
2 new tests in tests/cobol_pipeline.rs, 1 in cross_target_matrix.rs.

## Known limitations (M25+ candidates)

- **Sign (S) not modeled**: PIC S9(5)V99 currently parses identically to
  PIC 9(5)V99. COBOL semantics for negative-to-unsigned-field (absolute value
  conversion) are not enforced. Negative values pass through.
- **Variable-source truncation**: only LiteralFloat sources are truncated
  at parse time. MOVE WS-X TO WS-Y with WS-X holding 5.257 will not truncate
  at runtime to Y scale. This needs a runtime truncation mechanism (new
  Statement::MoveScaled variant or translator-side insertion) which is a
  bigger change - deferred to M25.
- **Rounding (ROUNDED keyword)**: not supported. Always truncates.
- **Trailing zero display**: Loom displays f64 as-is. COBOL would show
  "5.20" for scale 2 where Loom shows "5.2". Pre-existing, not fixed.
- **No ON SIZE ERROR / numeric overflow**: not checked.
- **PIC S9(5) (signed int, no scale)**: still maps to PicType::Numeric
  with no scale info. S flag is not extracted.
- **Case-sensitive variable lookup**: truncate_moves matches target name
  against variables by exact string. If COBOL source mixes case between
  WORKING-STORAGE and MOVE statements, lookup fails silently (no truncation).
- **pic_parser.rs**: scale extraction not implemented there (scale: 0). If
  pic_parser is used for COBOL-adjacent sources via shared code paths, this
  means the scale would not apply for those. Best practice: check if any
  input goes through pic_parser (separate probe needed).
- **Nested compound targets**: MOVE 5.257 TO WS-A WS-B (multi-target) not
  supported - parser emits only the first target. Pre-existing.

## Files changed

- src/ir.rs - PicType::Decimal { scale: u32 }
- src/parser_cobol.rs - extract_scale, lookup_scale, truncate_float, truncate_moves
- src/pic_parser.rs - PicType::Decimal { scale: 0 }
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/pic_scale/ - new fixture
- docs/M24_PIC_SCALE.md - this document
