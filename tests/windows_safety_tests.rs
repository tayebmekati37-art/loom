// M12.1 - tests for windows_safety::analyze.

use loom::ir::{Program, Source, Statement};
use loom::windows_safety::{analyze, Severity};

fn prog(stmts: Vec<Statement>) -> Program {
    Program { variables: Vec::new(), paragraphs: Vec::new(), statements: stmts }
}

fn call(name: &str, args: &[&str]) -> Statement {
    Statement::Call {
        program: name.to_string(),
        using_args: args.iter().map(|s| s.to_string()).collect(),
    }
}

#[test]
fn empty_program_no_findings() {
    let p = prog(vec![Statement::StopRun]);
    assert!(analyze(&p).is_empty());
}

#[test]
fn valid_createfilew_no_findings() {
    let p = prog(vec![
        call("CreateFileW", &["a", "b", "c", "d", "e", "f", "g"]),
        call("CloseHandle", &["h"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.is_empty(), "unexpected findings: {:?}", f);
}

#[test]
fn wrong_arg_count_warns() {
    let p = prog(vec![
        call("CreateFileW", &["a", "b"]),
        call("CloseHandle", &["h"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.iter().any(|x| x.severity == Severity::Warning && x.message.contains("expects 7")),
        "expected arg-count warning, got: {:?}", f);
}

#[test]
fn unknown_windows_api_warns() {
    let p = prog(vec![
        call("CreateMagicWidget", &["a"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.iter().any(|x| x.severity == Severity::Warning && x.message.contains("Unknown Windows API")),
        "expected unknown-api warning, got: {:?}", f);
}

#[test]
fn non_windows_call_ignored() {
    let p = prog(vec![
        call("MyCustomFunc", &["a"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.is_empty(), "custom function should not flag: {:?}", f);
}

#[test]
fn handle_leak_detected() {
    let p = prog(vec![
        call("CreateFileW", &["a", "b", "c", "d", "e", "f", "g"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.iter().any(|x| x.severity == Severity::Error && x.message.contains("handle leak")),
        "expected handle-leak error, got: {:?}", f);
}

#[test]
fn closehandle_before_stop_prevents_leak() {
    let p = prog(vec![
        call("CreateFileW", &["a", "b", "c", "d", "e", "f", "g"]),
        call("CloseHandle", &["h"]),
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(!f.iter().any(|x| x.message.contains("handle leak")),
        "should not flag leak when CloseHandle present: {:?}", f);
}

#[test]
fn call_inside_if_is_checked() {
    use loom::ir::Condition;
    let p = prog(vec![
        Statement::If {
            condition: Condition { left: "A".to_string(), operator: "=".to_string(), right: "1".to_string() },
            then_branch: vec![call("CreateMagicWidget", &["x"])],
            else_branch: None,
        },
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.iter().any(|x| x.message.contains("Unknown Windows API")),
        "nested call should be checked: {:?}", f);
}

#[test]
fn call_inside_perform_is_checked() {
    let p = prog(vec![
        Statement::Perform {
            name: None,
            body: vec![call("CreateMagicWidget", &["x"])],
        },
        Statement::StopRun,
    ]);
    let f = analyze(&p);
    assert!(f.iter().any(|x| x.message.contains("Unknown Windows API")),
        "call inside perform should be checked: {:?}", f);
}

#[test]
fn unused_source_import_warning_check() {
    let _ = Source::Literal(0);
}
