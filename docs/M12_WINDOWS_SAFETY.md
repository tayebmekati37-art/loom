# M12 Windows API Safety Analyzer

## What it is

`src/windows_safety.rs` walks Loom's IR and reports structural issues
in the use of Windows API calls. It uses `windows_model::find()` (M9.1a)
for API metadata and treats `Statement::Call` as the API-call
representation (`program` = API name, `using_args` = args). No new IR
variant was added.

## What is checked (M12.1)

| Check | Severity | Trigger |
|---|---|---|
| Unknown Windows API | Warning | `Call` name starts with a known API stem but is not in `windows_model::APIS` |
| Wrong arg count | Warning | Call to a modeled API whose `using_args.len()` != `api.params.len()` |
| Handle leak (rough) | Error | `CreateFileW` present in program, no `CloseHandle` before `StopRun` |

## What is NOT checked (documented limitation)

These are honest scope boundaries, not bugs:

- **Argument direction** (In / Out / InOut). The parser produces argument
  names only, not types. Verifying that an Out argument is writable, or
  that an In argument is initialized, requires type information the parser
  does not yet provide.
- **Handle aliasing** after close. If a program copies a handle to another
  variable and then calls `CloseHandle` on the original, the copy is
  invalid. Catching this needs full reaching-definitions dataflow across
  the IR — an M7-scope analysis that the current liveness engine does not
  implement.
- **GetLastError after failure** — flow-sensitive, requires tracking call
  success. Not implemented.
- **Thread safety, concurrency** — not modeled.
- **Kernel-mode APIs** — no WDK on the M9/M12 build host. Only user-mode
  APIs are in the model.

## How to run

    loom analyze-windows -f path/to/program.cob -l cobol

Output shape:

    N finding(s):
    [Severity] Some("ApiName"): detailed message
    ...

or `No findings.` when clean.

## Reproduction tests

- `tests/windows_safety_tests.rs` — 10 unit tests, one per finding class.
- `tests/analyze_windows_cli.rs` — 2 CLI tests, one asserting findings on
  the `call_finding` fixture and one asserting no findings on the
  `hello` fixture.

Run both:

    cargo test --test windows_safety_tests
    cargo test --test analyze_windows_cli

## Acceptance (per handoff section 5)

- "The analyzer catches the tested classes of issues and explains findings."
  - Three classes implemented (unknown API, wrong arg count, handle leak).
  - Each has one or more tests asserting it fires.
  - Each `Finding` includes a human-readable `message`.
- "Do not claim that it can prove all Windows driver code safe."
  - Explicitly listed above: argument direction, aliasing, error handling,
    thread safety, kernel-mode all remain unchecked.
- Further claims about "proving safety" would require formal methods, which
  this is not.

## How to extend

Adding a new check:

1. Add a function `fn check_<name>(stmts, out)` to `windows_safety.rs`.
2. Recursively walk `If`, `For`, `Perform`, `PerformUntil`, `PerformVarying`
   bodies (see `check_calls` for the pattern).
3. Add a unit test to `tests/windows_safety_tests.rs` that constructs a
   minimal `Program` triggering the new check.
4. If the new check is flow-sensitive, document it as a limitation of
   M12.1 and defer to a future milestone rather than shipping a rough
   version.

## What M12 is NOT

- Not a formal verifier. Cannot prove memory safety, no use-after-free,
  etc. Reports structural red flags based on the model.
- Not comprehensive API coverage. Only the 4 user-mode APIs in
  `windows_model::APIS` are modeled. Calls to other APIs get an Unknown
  Windows API warning.
- Not a runtime checker. Analyzes static IR; does not instrument
  execution.

These boundaries are honest per the handoff rules. If a user wants more
coverage, the correct step is to expand `windows_model::APIS` (documented
in docs/M9_WINDOWS_API_MODEL.md) and add checks incrementally, not to
claim the analyzer is more powerful than it is.
