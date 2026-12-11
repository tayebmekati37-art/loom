# M13 Safe Abstraction Generator

## What it does

Given a Windows API name in `windows_model::APIS`, `safe_abstraction`
produces a data-driven spec for a safe RAII wrapper and emits Rust
source code for it.

Currently: `CreateFileW` -> `SafeFileHandle` (close: `CloseHandle`).
Non-HANDLE APIs (`ReadFile`, `CloseHandle`, `GetLastError`) return
`None` from `generate_safe_wrapper` — they are not resource-owning.

## Emitted shape

For `CreateFileW`:

    pub struct SafeFileHandle { handle: HANDLE }

    impl SafeFileHandle {
        pub unsafe fn from_raw(handle: HANDLE) -> Self { Self { handle } }
        pub fn as_raw(&self) -> HANDLE { self.handle }
    }

    impl Drop for SafeFileHandle {
        fn drop(&mut self) { unsafe { CloseHandle(self.handle); } }
    }

The `unsafe` surface is deliberately minimal: only `from_raw` (where
the caller promises the handle is valid) and `Drop` (which calls the
close function). Everything else is safe.

## Safety contracts (from SafeWrapperSpec.safety_contract)

1. The wrapper owns the HANDLE and calls CloseHandle exactly once in Drop.
2. Caller must not duplicate or extract the raw handle for later use.
3. Caller must not use the handle after drop (enforced by ownership).
4. The constructor returns Err(GetLastError()) if CreateFileW returns
   INVALID_HANDLE_VALUE.

Contract 1 is enforced by the type system (Drop runs exactly once per
value). Contract 3 is enforced by Rust ownership (the wrapper is moved,
not copied; drop consumes it). Contracts 2 and 4 are caller obligations
documented but not mechanically enforced — the wrapper can still be
`mem::forget`-ed, and `from_raw` takes any handle.

## What M13.2 proves by compilation

`tests/safe_abstraction_compile.rs` takes the emitted string, prepends
a mock (`type HANDLE = i32; fn CloseHandle(h: HANDLE) { println!(...) }`),
appends a driver `main`, compiles with `rustc`, runs, and asserts:

- `as_raw()` returns the exact value passed to `from_raw` (handle
  roundtrips)
- `CloseHandle` fires exactly once per wrapper instance
- `Drop` fires at end-of-scope (between INSIDE and AFTER prints)

These are the three concrete behaviors M13 acceptance criteria demand.

## What M13 does NOT prove (honest limitations)

- **Real Windows compilation** — the test uses `type HANDLE = i32;`
  and a mock `CloseHandle`. Actual compilation against real Windows
  types and the real `CloseHandle` signature needs the WDK, which is
  not installed on this build host (same blocker as M10/M11).
- **`INVALID_HANDLE_VALUE` handling** — the current `from_raw` accepts
  any handle. A production wrapper would need a fallible constructor
  (`try_new`) that calls the real `CreateFileW` and checks for
  `INVALID_HANDLE_VALUE` before constructing the wrapper. Not
  implemented because it requires the WDK to compile.
- **Handle aliasing / `mem::forget`** — Drop semantics can be bypassed
  by `std::mem::forget`. The wrapper cannot prevent this; it is a
  Rust language property, not a wrapper design flaw. Documents the
  caller obligation.
- **Other APIs** — only `CreateFileW` is wrapped. Extending is a
  per-API decision; the module structure supports adding more.

## How to extend

Adding another safe wrapper:

1. Add a case to the `match api_name` in `generate_safe_wrapper`.
2. Provide `wrapper_name` and `close_fn`. If the API does not return
   a resource (BOOLEAN, DWORD, etc.), keep it returning `None` from
   `generate_safe_wrapper` — non-resource APIs do not need RAII.
3. Add the corresponding safety contracts to `safety_contract`.
4. Add a compile+run test to `tests/safe_abstraction_compile.rs`.

## Acceptance (per handoff section 5)

- "The prototype generates or assists with tested abstractions for the
  selected APIs."
  - Generated: `emit_source` produces the RAII wrapper for `CreateFileW`.
  - Tested: 4 compilation+execution tests in `safe_abstraction_compile.rs`
    plus 8 specification tests in `safe_abstraction_tests.rs`.
- "with explicit safety contracts"
  - The 4-point contract in `SafeWrapperSpec.safety_contract` and
    reproduced above.
- "and honest limitations."
  - The "What M13 does NOT prove" section above.
- "Do not describe generated wrappers as safe solely because they compile."
  - Contracts 2 and 4 are caller obligations the type system does not
    enforce. Compilation proves Drop fires; it does not prove the
    wrapper is safe against a caller that violates the obligations.

M13 closed after this milestone. M10, M11, and any "real" (WDK-compiled)
safe wrappers remain blocked by WDK absence, documented in the M10
diagnostic. Deferred to a future milestone where WDK is available.
