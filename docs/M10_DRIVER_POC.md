# M10: Tiny Rust Windows Driver POC

## Status: 
SCAFFOLDED (build blocked — see limitations)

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
PARTIAL — scaffold + build attempt documented; build blocked by toolchain version alignment.

- "and its limitations are documented."
  - MET — 4 limitations listed above.

## Next milestone

M11 (C/C++ → Rust driver prototype) depends on M10 having a working
Rust driver target. If M10 build remains blocked on this host, M11
should be deferred until a matching WDK/eWDK + windows-drivers-rs
combination is verified.
