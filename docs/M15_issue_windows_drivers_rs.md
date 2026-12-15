## Problem

When building a KMDF driver against wdk-build 0.3, some older examples
reference `wdk_build::configure_cargo_for_wdf_sys_build()`. This function
does not exist in 0.3. Following those examples results in:

    error[E0425]: cannot find function `configure_cargo_for_wdf_sys_build` in crate `wdk_build`

## Additional confusion

Adding `wdk-sys = "0.2"` as a direct dependency alongside `wdk = "0.3"`
causes a Cargo resolver error:

    package `wdk-sys` links to the native library `wdk`, but it conflicts
    with a previous package which links to `wdk` as well:
    package `wdk-sys v0.2.0`

Users should only depend on `wdk` (which re-exports `wdk::sys::*`).

## Suggested doc fix

Getting-started docs / examples should use:

    fn main() -> Result<(), wdk_build::ConfigError> {
        wdk_build::Config::from_env_auto()?
            .kmdf("1.33")
            .umdf(None)
            .config()
    }

And note that `wdk-sys` should NOT be a direct dependency; `wdk` re-exports it.

## Evidence

Encountered while building a minimal KMDF driver as part of the M10
milestone of an independent Rust legacy-modernization project (Loom).
Full traces at https://github.com/tayebmekati37-art/loom/tree/master/drivers/poc.

