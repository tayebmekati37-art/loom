// M13.2 - compile and run the emitted safe-abstraction wrapper.
//
// Approach: take the string from emit_source, prepend a mock
// HANDLE + CloseHandle that records calls via println!, append a
// small main, compile with rustc, run, and verify:
//   - as_raw returns the original handle value
//   - Drop fires exactly once per wrapper instance
//   - CloseHandle receives the original handle value

use loom::safe_abstraction::{emit_source, generate_safe_wrapper};
use std::process::Command;

fn build_and_run(wrapper_src: &str, main_body: &str) -> String {
    let mock = "type HANDLE = i32;\nfn CloseHandle(h: HANDLE) { println!(\"CLOSEHANDLE_CALLED:{}\", h); }\n\n";
    let full = format!("{}{}\nfn main() {{\n{}\n}}\n", mock, wrapper_src, main_body);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.rs");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin = tmp.path().join(bin_name);
    std::fs::write(&src, &full).expect("write source");
    let status = Command::new("rustc")
        .arg(&src).arg("-o").arg(&bin)
        .status().expect("rustc must be available");
    assert!(status.success(), "rustc failed:\n{}", full);
    let out = Command::new(&bin).output().expect("run compiled binary");
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").trim().to_string()
}

#[test]
fn compiled_wrapper_preserves_handle_via_as_raw() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    let main_body = "    let h = unsafe { SafeFileHandle::from_raw(42) };\n    println!(\"AS_RAW:{}\", h.as_raw());";
    let stdout = build_and_run(&src, main_body);
    assert!(stdout.contains("AS_RAW:42"), "as_raw should return 42, got: {}", stdout);
    assert!(stdout.contains("CLOSEHANDLE_CALLED:42"), "CloseHandle should see 42, got: {}", stdout);
}

#[test]
fn compiled_wrapper_drops_exactly_once() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    let main_body = "    let _h = unsafe { SafeFileHandle::from_raw(9) };";
    let stdout = build_and_run(&src, main_body);
    let count = stdout.matches("CLOSEHANDLE_CALLED:9").count();
    assert_eq!(count, 1, "CloseHandle should fire exactly once from Drop, got {} in: {}", count, stdout);
}

#[test]
fn compiled_wrapper_drop_fires_at_end_of_scope() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    let main_body = "    {\n        let _h = unsafe { SafeFileHandle::from_raw(7) };\n        println!(\"INSIDE_SCOPE\");\n    }\n    println!(\"AFTER_SCOPE\");";
    let stdout = build_and_run(&src, main_body);
    let lines: Vec<&str> = stdout.lines().collect();
    let inside = lines.iter().position(|l| *l == "INSIDE_SCOPE").expect("INSIDE_SCOPE missing");
    let close = lines.iter().position(|l| l.starts_with("CLOSEHANDLE_CALLED:7")).expect("CloseHandle call missing");
    let after = lines.iter().position(|l| *l == "AFTER_SCOPE").expect("AFTER_SCOPE missing");
    assert!(inside < close && close < after, "Drop should fire between INSIDE and AFTER, got: {:?}", lines);
}

#[test]
fn emitted_source_compiles_with_mock_types() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    let main_body = "    // no-op main body; just verify the wrapper compiles";
    let _ = build_and_run(&src, main_body);
    // reaching here = compilation succeeded
}
