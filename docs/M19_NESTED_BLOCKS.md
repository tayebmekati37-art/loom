# M19 - Nested Blocks (IF/EVALUATE/PERFORM) + ELSE support

Refactors COBOL block parsing so IF, EVALUATE, and block-form PERFORM can
nest inside each other. Also adds ELSE support for IF.

## Root cause fixed

Prior to M19, the COBOL parser had three top-level block collectors in the
main loop (added one by one in M3, M17-era PERFORM handling, and M18). They
called parse_statement directly for body lines. parse_statement had no
knowledge of blocks:

- IF inside IF: outer IF collector received "IF X = 1" as a body line, called
  parse_statement which returned If with empty then_branch. Inner body lines
  got pushed to outer IF. Silent data loss.
- EVALUATE inside IF: parse_statement("EVALUATE ...") -> bail Unknown
  statement. Hard parse failure.
- IF inside EVALUATE WHEN body: same silent-empty-body bug.
- IF-ELSE: parse_statement("ELSE") -> bail Unknown statement. No ELSE.

## Changes

### New: parse_block_statement
Recursive block-aware dispatcher in src/parser_cobol.rs:
- Detects EVALUATE / IF / PERFORM UNTIL / bare PERFORM (block form)
- Collects body lines via recursive parse_block_statement calls (was
  parse_statement)
- Falls back to parse_statement for non-block lines
- Handles ELSE in IF collectors (then_body/else_body split)

### Top-level main loop simplified
Replaces the three top-level collectors (EVALUATE/IF/PERFORM) with a single
call to parse_block_statement. The collectors now exist in one place.

### resolve_performs: Evaluate arm
Previously resolve_performs recursed through Perform, If, PerformUntil,
PerformVarying, For - but not Evaluate. A PERFORM inside an EVALUATE WHEN
body would have been left unresolved (name Some, body empty). Added:

    Statement::Evaluate { when_clauses, .. } => {
        for clause in when_clauses {
            resolve_performs(clause.body.as_mut_slice(), paragraphs, depth + 1);
        }
    }

### ELSE support
IF now supports ELSE at any nesting level. IR: Statement::If { else_branch }
already existed; translator already emitted else branches. Only the parser
was missing it.

## Verification

New fixture tests/cobol/nested_blocks/:
- IF with ELSE, condition false -> ELSE branch -> "ELSE-OK"
- IF -> EVALUATE -> WHEN 1 -> IF -> DISPLAY "DEEP-NEST"
- Expected output: ELSE-OK / DEEP-NEST

Tests:
- 2 new tests in tests/cobol_pipeline.rs (Rust + Python)
- 1 new test in tests/cross_target_matrix.rs (Rust + Python + C++)

All existing tests must stay green (parse_block_statement refactor is the
biggest regression risk - existing fixtures exercise flat IF, PERFORM,
EVALUATE, PAYROLL, COMPUTE, expr_rules, etc.).

## What now works (previously failed or silently wrong)

- IF inside IF (any depth)
- EVALUATE inside IF
- IF inside EVALUATE WHEN body
- EVALUATE inside EVALUATE
- PERFORM (paragraph) inside EVALUATE WHEN body (resolve_performs fix)
- PERFORM (block form) inside IF
- IF-ELSE at any nesting level

## Known limitations (still)

- Single-line WHEN inline bodies (WHEN 1 DISPLAY 'ONE') go through
  parse_statement not parse_block_statement - a nested block on the same
  line as WHEN would not be collected. Multi-line WHEN bodies work fully.
- EXEC SQL blocks still handled in the top-level main loop only - an EXEC
  SQL inside a nested block will hit parse_statement -> bail Unknown.
  Rare in practice; documented.
- Paragraphs (label + body) are still collected at top level only. A label
  inside a nested block is not recognized as a paragraph.
- PERFORM VARYING nested inside a block: parser arm exists in parse_statement
  for "PERFORM VARYING" - but parse_block_statement only routes "PERFORM"
  (bare) and "PERFORM UNTIL" through the block collector. A PERFORM VARYING
  inside IF would fall through to parse_statement -> PerformVarying with
  empty body. Not exercised by fixtures.
- Two-pass label resolution: resolve_performs recurses into Evaluate now, but
  paragraph labels must still be top-level.
- ELSE-IF chains not implemented. Only single ELSE.

## Files changed

- src/parser_cobol.rs - new parse_block_statement, chain removal, ELSE,
  resolve_performs Evaluate arm
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/nested_blocks/program.cob - new fixture
- tests/cobol/nested_blocks/expected.txt - expected output
- docs/M19_NESTED_BLOCKS.md - this document
