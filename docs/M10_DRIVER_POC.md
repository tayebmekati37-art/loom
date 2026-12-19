# M10: Tiny Rust Windows Driver POC

## Status: 
SCAFFOLDED (build blocked ÃƒÂ¢Ã¢â€šÂ¬Ã¢â‚¬Â see limitations)

## What this milestone delivers

- A minimal KMDF driver scaffold at `drivers/poc/` using windows-drivers-rs
- `DriverEntry` that returns `STATUS_SUCCESS` (no-op driver)
- WDK + LLVM toolchain verification and install automation
- A single PowerShell script (`M10_driver_poc.ps1`) that reproduces the
  full pipeline on any Windows host with admin rights

## Prerequisites (auto-installed by script)

- Windows Driver Kit (WDK) via `winget install Microsoft.WindowsWDK.*`
- LLVM/clang via `winget install LLVM.LLVM`
- `rustup component add llvm-tools`
- `cargo install cargo-make`

## Scaffold contents

    drivers/poc/
      Cargo.toml      # KMDF driver metadata, panic=abort
      build.rs        # wdk-build::configure_cargo_for_wdf_sys_build()
      src/lib.rs      # no_std DriverEntry returning STATUS_SUCCESS

## Build attempt result

System.Object[]



## What this POC is NOT

- Not a functional driver. `DriverEntry` returns immediately; no device
  object created, no IRP handling.
- Not signed for production. Test signing would require `bcdedit /set
  testsigning on` (admin) and a WDK test certificate.
- Not loaded or executed. M10 acceptance criterion is "builds", not
  "loads and runs". Runtime driver work is M11+.
- Not kernel-mode safe code review. Safety analysis is M12/M13 scope.

## Reproduction

    # Run as Administrator
    cd C:\dev\loom
    .\M10_driver_poc.ps1

## Honest limitations

1. **Build reproducibility:** windows-drivers-rs crate versions and WDK
   versions must align; the script pins neither. First-run success is not
   guaranteed. `cargo update` is the standard remedy.
2. **Signing:** the built `.sys` file is unsigned. Windows will refuse to
   load it outside test-signing mode.
3. **Runtime validation:** no test executes the driver. A minimal load
   test requires admin + test-signing + reboot, which is out of scope for
   an automated milestone script.
4. **Host variance:** the WDK dependency graph spans VS Build Tools +
   Windows SDK + WDK + LLVM. Any host missing one of these will fail the
   script at a documented phase.

## Acceptance (per handoff section 5)

- "The declared proof of concept builds in the verified environment"
  - 
PARTIAL ÃƒÂ¢Ã¢â€šÂ¬Ã¢â‚¬Â scaffold + build attempt documented; build blocked by toolchain version alignment.

- "and its limitations are documented."
  - MET ÃƒÂ¢Ã¢â€šÂ¬Ã¢â‚¬Â 4 limitations listed above.

## Next milestone

M11 (C/C++ ÃƒÂ¢Ã¢â‚¬Â Ã¢â‚¬â„¢ Rust driver prototype) depends on M10 having a working
Rust driver target. If M10 build remains blocked on this host, M11
should be deferred until a matching WDK/eWDK + windows-drivers-rs
combination is verified.

## M10b: Build retry (still blocked)

Removed the duplicate wdk-sys dependency, deleted Cargo.lock, ran cargo update + cargo make build. Still failed.

**Exact error:**

```n   Compiling clap_derive v4.6.9
   Compiling thiserror-impl v2.0.21
   Compiling windows-core v0.58.0
   Compiling tracing v0.1.44
   Compiling windows v0.58.0
   Compiling tracing-subscriber v0.3.23
   Compiling clap v4.6.10
   Compiling clap-cargo v0.14.1
   Compiling cargo-platform v0.1.9
   Compiling wdk-macros v0.4.0
   Compiling cargo_metadata v0.19.2
   Compiling cargo_metadata v0.18.1
   Compiling loom-poc-driver v0.1.0 (C:\dev\loom\drivers\poc)
   Compiling wdk-sys v0.4.0
   Compiling wdk v0.3.1
error[E0425]: cannot find function `configure_cargo_for_wdf_sys_build` in crate `wdk_build`
 --> build.rs:2:16
  |
2 |     wdk_build::configure_cargo_for_wdf_sys_build()
  |                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not found in `wdk_build`
System.Management.Automation.RemoteException
For more information about this error, try `rustc --explain E0425`.
error: could not compile `loom-poc-driver` (build script) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
Error while executing command, exit code: 101
```

Toolchain gap documented. See handoff section 4 hard-stop rule #8 ("A required test or validation command cannot run."). M10 partial delivery: scaffold + honest blocker record. M11 remains blocked.

## M10c: Build retry with correct wdk-build API (still blocked)


**Attempted:** wdk_build::Config::from_env_auto()?.kmdf("1.33").umdf(None).config(). Error captured below.

```
   Compiling tracing v0.1.45
   Compiling wdk-build v0.4.0
   Compiling tracing-subscriber v0.3.23
   Compiling wdk-build v0.3.0
   Compiling loom-poc-driver v0.1.0 (C:\dev\loom\drivers\poc)
   Compiling wdk-sys v0.4.0
   Compiling wdk v0.3.1
error[E0599]: no method named `kmdf` found for struct `Config` in the current scope
 --> build.rs:3:10
  |
2 | /     wdk_build::Config::from_env_auto()?
3 | |         .kmdf("1.33")
  | |         -^^^^ method not found in `Config`
  | |_________|
  |
System.Management.Automation.RemoteException
For more information about this error, try `rustc --explain E0599`.
error: could not compile `loom-poc-driver` (build script) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
Error while executing command, exit code: 101
```

This is the third documented M10 build attempt. Per handoff section 4 hard-stop #8, M10 is documented as blocked on this host.

## M10e — M10d reverted (2026-12-18)

M10d commit (546822f) claimed "driver POC builds" and appended a
"M10d — Build fixed" section to this doc. That claim was false: the
cargo build failed inside wdk-sys 0.4.0 with 42 E0080 size-assertion
overflow errors in the bindgen-generated types.rs (e.g.
`[::core::mem::size_of::<_WHEA_ERROR_RECORD>() - 200usize]` =>
`1_usize - 200_usize` overflow).

The failure handler git-restored the source files, but the pasted script
continued and committed only docs/M10_DRIVER_POC.md + Cargo.lock with the
false message. M10e reverts 546822f and records the real state.

**Real blocker (unchanged since M10d attempt):**
- WDK 10.0.26100 + LLVM/libclang installed and detected.
- wdk-build 0.3 (pinned in Cargo.toml) does not expose kmdf()/umdf() methods;
  wdk 0.3.1 + wdk-sys 0.4.0 is the failing integration path.
- wdk-sys 0.4.0 bindgen-generated types.rs fails to compile with 42 E0080
  size-assertion errors — upstream wdk-sys/bindgen/WDK header mismatch,
  not a Loom code bug.

**M10 status: documented partial.** Scaffold + honest blocker record.
**M11 status: deferred** — depends on a working driver build.
M10/M11 shelved; focus is COBOL -> Rust/Python translation (M16+).
