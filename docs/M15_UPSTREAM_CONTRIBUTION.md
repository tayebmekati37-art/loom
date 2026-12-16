# M15 â€” Upstream Contribution

Target: https://github.com/microsoft/windows-drivers-rs
Type: issue (documentation)
Title: `wdk-build 0.3: configure_cargo_for_wdf_sys_build does not exist; use Config::from_env_auto`

## Why

Loom M10 built a minimal KMDF driver. Two friction points:
- `configure_cargo_for_wdf_sys_build` does not exist in wdk-build 0.3
- `wdk-sys` as direct dep conflicts with `wdk` (both set `links = "wdk"`)

Correct usage:
    wdk_build::Config::from_env_auto()?.kmdf("1.33").umdf(None).config()

Only depend on `wdk`; it re-exports `wdk::sys::*`.

## Prepared artifacts
- `docs/M15_issue_windows_drivers_rs.md` â€” the issue body
- `docs/M10_DRIVER_POC.md` â€” M10/M10b/M10c traces

## Submission status: 
SUBMITTED
URL: https://github.com/microsoft/windows-drivers-rs/issues/779

## If manual submission is needed
1. `gh auth login` (once)
2. `gh issue create --repo microsoft/windows-drivers-rs --title "..." --body-file docs/M15_issue_windows_drivers_rs.md`
3. Record URL above and commit

## Honest limits
- **Not acceptance.** Per handoff section 5: "Do not claim acceptance or merging before it occurs."
- **Issue, not PR.** A code patch would need the exact current README/docs content; without inspecting upstream, an issue is the safer form.
- **Single attempt.** If the target repo rejects the contribution, that is outside Loom's control.

