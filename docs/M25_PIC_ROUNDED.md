# M25 - Variable-source truncation + ROUNDED

Completes the PIC scaling story from M24: truncation (and now ROUNDED)
apply to variable-to-scaled-target assignments, not just literal sources.

## What was added

### IR (src/ir.rs)
- Statement::MoveScaled { source, target, scale, rounded }
- Statement::MoveRounded { source, target } (transient - parser post-pass
  normalizes away)

### Parser (src/parser_cobol.rs)
- MOVE arm detects ROUNDED (5th token) -> emits MoveRounded; else plain Move
- round_float - COBOL half-away-from-zero rounding
- try_normalize_move - replaces MoveRounded / scaled-target Move with the
  right normalized form (parse-time truncate for literal sources, MoveScaled
  for variable sources, plain Move for unscaled targets)
- truncate_moves calls try_normalize_move per statement, then recurses

### Translators
- Rust: target = (src * factor).trunc() / factor; or + signum*0.5 for ROUNDED
- Python: target = int(src * factor) / factor; or + (0.5 if >=0 else -0.5)
- C++: target = std::trunc(src * factor) / factor; or + std::copysign
- C++ header gains #include <cmath>

### main.rs
- collect_variables gains MoveScaled + MoveRounded arms (that match has no
  wildcard)

### interpreter.rs (M25v2)
- Outer match stmt is exhaustive (no wildcard) - M25v2 added explicit no-op
  arms: MoveScaled { .. } => {} and MoveRounded { .. } => {}
- The initial M25 attempt missed this (my M25 probe detected a nested
  wildcard and misreported the outer match as wildcard-guarded)

## Verification

Fixture tests/cobol/pic_scale_var/:
- MOVE 5.375 TO WS-RAW (PIC 9(5)V999) -> 5.375 (exact f64)
- MOVE WS-RAW TO WS-TRUNC (PIC 9(5)V99) -> 5.37 (truncate)
- MOVE WS-RAW TO WS-ROUND ROUNDED -> 5.38 (half away from 0)
- Expected: 5.37 / 5.38

5.375 = 43/8 exactly in binary - no float drift.

## Known limitations

- Half-away-from-zero for negative values: uses signum/copysign correctly,
  but fixtures cover positive only
- Float precision at scale >= 3 for non-binary fractions: e.g. 5.257 at
  scale 3 truncates to 5.256 due to f64
- No COMPUTE ROUNDED - ROUNDED only on MOVE
- Interpreter no-op arms mean scaled moves through the interpreter do not
  update the target. Parser/translator path (COBOL pipeline) is unaffected
- PIC S sign not extracted (M24 limit)
- ROUNDED on unscaled target silently falls back to Move
- No static PIC X -> PIC 9 rejection

## Files changed

- src/ir.rs - MoveScaled + MoveRounded variants + naming function arms
- src/parser_cobol.rs - MOVE ROUNDED + round_float + try_normalize_move
- src/translate_rust.rs - MoveScaled + MoveRounded arms
- src/translate_python.rs - MoveScaled + MoveRounded arms
- src/translate_cpp.rs - MoveScaled + MoveRounded arms + <cmath> header
- src/main.rs - collect_variables MoveScaled + MoveRounded arms
- src/interpreter.rs - MoveScaled + MoveRounded no-op arms (M25v2)
- tests/cobol_pipeline.rs - 2 new tests
- tests/cross_target_matrix.rs - 1 new test
- tests/cobol/pic_scale_var/ - new fixture
- docs/M25_PIC_ROUNDED.md - this document
