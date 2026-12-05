# M9 Windows API Model

## What is modeled

A small, explicit set of Windows *user-mode* APIs covering the
file-open/read/close/error lifecycle:

| API             | DLL           | Purpose                       | Resource lifetime     |
|-----------------|---------------|-------------------------------|-----------------------|
| `CreateFileW`   | `kernel32.dll`| Open a file, get a HANDLE     | Owned HANDLE (must CloseHandle) |
| `ReadFile`      | `kernel32.dll`| Read bytes into a buffer      | None                  |
| `CloseHandle`   | `kernel32.dll`| Release a HANDLE              | Consumes the HANDLE   |
| `GetLastError`  | `kernel32.dll`| Fetch thread-local error code | None                  |

Each `WinApi` records: name, DLL, kind (UserMode / KernelMode),
return type, parameter list with direction (In / Out / InOut), safety
notes, resource lifetime, error handling, and an authoritative
`learn.microsoft.com` documentation URL.

## Why user-mode only

The M9 build host has the Windows SDK 10.0.26100.0 installed but does
**not** have the WDK (Windows Driver Kit). Modeling kernel-mode APIs
(`IoCreateDevice`, `DriverEntry`, etc.) would be honest representation
without ability to validate compilation against real WDK headers.
M10 is the driver milestone; the WDK gap will be addressed there.

This is documented, not hidden: `by_kind(WinApiKind::KernelMode)`
returns an empty vector, and a test asserts this explicitly.

## What the model is not

- **Not** FFI. No `extern "C"`, no `#![link]`, no `windows-sys`
  dependency. The module compiles and runs on any target.
- **Not** comprehensive. Four APIs, chosen to cover one complete
  use-case lifecycle. Expanding is a per-milestone decision (see
  "How to extend" below).
- **Not** a safety analyzer. Records documented safety constraints;
  does not attempt to verify user code against them. That is M12
  (Windows-specific safety analyzer).

## Structural invariants (checked by `validate()`)

- Every API has non-empty name, DLL, return_type, docs_url,
  error_handling.
- Every API has at least one safety note.
- Every parameter has non-empty name and type.

`validate()` returns `Ok(())` today and a test asserts this. It will
fail if future additions omit any of the above.

## SDK version pin

`API_MODEL_VERSION = "10.0.26100.0"` records the SDK version against
which the model was authored. A test asserts this value. When the SDK
is upgraded, M9.1b's test will fail and force a re-review of the
underlying API signatures (documentation links, param counts).

## How to extend

Adding a new API to the model:

1. Append a `WinApi { ... }` entry to `APIS` in `src/windows_model.rs`.
   Copy an existing entry as template. Populate all fields.
2. Run `cargo test --lib` to confirm `validate()` still passes.
3. Add a test to `tests/windows_model_tests.rs` asserting the new
   API's presence, param count, and any resource_lifetime expectation.
4. Add a row to the table above.

Do not add kernel-mode entries until M10 and the WDK toolchain are
available. If you must model a kernel API ahead of M10, document the
fact that it is unverified and mark the `by_kind(KernelMode)` test
accordingly.

## Acceptance (per handoff section 5)

- "The chosen APIs have a documented, testable model."
  - Documented: this file plus per-API `docs_url`.
  - Testable: 17 tests in `tests/windows_model_tests.rs`.
- "Do not imply comprehensive coverage of Windows APIs."
  - Model has 4 APIs. Explicitly stated in scope above.

M9 closed. M10 (driver POC) is next and will require WDK installation
before it can proceed.
