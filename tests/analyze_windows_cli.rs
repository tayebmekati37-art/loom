// M12.2 - CLI integration tests for `loom analyze-windows`.

use std::process::Command;

#[test]
fn analyze_windows_reports_findings_for_call_fixture() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob = format!("{}/tests/cobol/call_finding/program.cob", dir);
    let out = Command::new(env!("CARGO_BIN_EXE_loom"))
        .args(["analyze-windows", "-f", &cob, "-l", "cobol"])
        .output()
        .expect("run loom analyze-windows");
    assert!(out.status.success(), "loom exited non-zero");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("2 finding(s)"), "expected 2 findings, got: {}", stdout);
    assert!(stdout.contains("expects 7"), "expected arg-count warning, got: {}", stdout);
    assert!(stdout.contains("handle leak"), "expected handle-leak error, got: {}", stdout);
}

#[test]
fn analyze_windows_no_findings_for_hello_fixture() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob = format!("{}/tests/cobol/hello/program.cob", dir);
    let out = Command::new(env!("CARGO_BIN_EXE_loom"))
        .args(["analyze-windows", "-f", &cob, "-l", "cobol"])
        .output()
        .expect("run loom analyze-windows");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("No findings"), "expected no findings, got: {}", stdout);
}
