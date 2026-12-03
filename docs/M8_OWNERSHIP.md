# M8 Ownership: String MOVE

## The bug

For COBOL `MOVE WS-A TO WS-B` where both WS-A and WS-B are `PIC X`
(classified as `PicType::Alpha` by parser_cobol, mapped to `String` by
translate_rust), the previous translator emitted:

    WS_B = WS_A;

In Rust that MOVES the String out of WS_A, invalidating it. Any
subsequent use of WS_A (e.g. `DISPLAY WS-A`) fails to compile:

    error[E0382]: use of moved value: `WS_A`

The bug was latent because no fixture in tests/cobol/ declared PIC X
variables. All existing fixtures are numeric (PIC 9 / PIC S9), which
map to `f64` (a Copy type), so `WS_B = WS_A;` was correct for them.

## The fix

translate_rust Move arm, `Source::Variable(v)` case:

    before: rust_ident(v)
    after:  format!("{}.clone()", rust_ident(v))

Now emits:

    WS_B = WS_A.clone();

## Why .clone() unconditionally

`.clone()` is correct for both String (real clone) and f64 (no-op,
since f64 is Copy: Clone::clone for f64 returns *self). So a
variable-to-variable MOVE always emits .clone() and always compiles.

The cost: for numeric MOVE this adds a redundant .clone() call. The
Rust compiler inlines it to a plain copy; clippy would flag it with
`clippy::clone_on_copy`, but cargo build produces no warning. If the
clippy noise becomes annoying, M8.2 can thread VariableDefinition
through translate_statement and emit .clone() only for Alpha types.

## What this means for other targets

Python: string assignment is a reference; Python strings are
immutable, so both names remain valid. No fix needed.

C++: std::string assignment copies. No fix needed.

Only Rust has ownership.

## What is NOT in scope for M8.1

- Type-aware emission (deferred to M8.2).
- Copy-vs-move analysis for other statement types (Compute, Display).
  Display borrows via println!, Compute uses expressions (mostly
  numeric); only Move was at risk.
- Explicit diagnostics for cases where MOVE cannot be translated
  safely (none currently exist; all COBOL MOVE variants are either
  literal or variable-to-variable, both now correct).

## Honest limitations

This is a fix, not a proof. We do not prove ownership safety in a
formal sense; we fix a specific class of ownership bug (String MOVE
triggers Rust move semantics) by always emitting .clone(). The
guarantee is empirical: the fixture tests/cobol/string_move/
triggers the bug, and the fix makes it pass, and the same fix is
verified across all three targets by cross_target_matrix.rs.

Further ownership concerns (aliasing, mutation through references,
lifetime boundaries in nested constructs) are not analyzed. If the
generated code starts using references or &mut, this becomes a real
analysis problem rather than an emit-fix problem.
