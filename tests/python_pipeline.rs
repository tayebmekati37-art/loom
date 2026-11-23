// M5.1 — end-to-end COBOL -> Python pipeline tests.
//
// Proves that COBOL source flows through:
//   parser_cobol::parse_program
//   -> translate_python::translate
//   -> python execution
//   -> stdout compared to expected.txt
//
// Scope: literal DISPLAY + STOP RUN only. Variables, arithmetic, and
// control flow are deferred to M5.2+.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_python;
use std::process::Command;

fn translate_cobol_to_python(source: &str) -> String {
    let statements = parser_cobol::parse_program(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: statements,
    };
    translate_python::translate(&function)
}

fn run_python(py_code: &str) -> String {
    let full = format!("{}\nif __name__ == '__main__':\n    translated_func()\n", py_code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let path = tmp.path().join("program.py");
    std::fs::write(&path, &full).expect("write generated source");

    let output = Command::new("python")
        .arg(&path)
        .output()
        .expect("python must be on PATH (M5.1 requires Python 3.x)");

    assert!(
        output.status.success(),
        "python failed:\nstdout: {}\nstderr: {}\ncode:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
        full
    );

    let raw = String::from_utf8_lossy(&output.stdout).to_string();
    raw.replace("\r\n", "\n").trim().to_string()
}

fn run_fixture(subdir: &str) {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/{}/program.cob", dir, subdir);
    let exp_path = format!("{}/{}/expected.txt", dir, subdir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "fixture {} mismatch:\n{}\n", subdir, py);
}

#[test]
fn hello_python_fixture_translates_and_runs() {
    run_fixture("tests/python/hello");
}

#[test]
fn two_python_fixture_translates_and_runs() {
    run_fixture("tests/python/two");
}

#[test]
fn python_translate_emits_def_keyword() {
    let py = translate_cobol_to_python("DISPLAY 'HELLO'");
    assert!(py.contains("def translated_func():"), "got:\n{}", py);
    assert!(py.contains(r#"print("HELLO")"#), "got:\n{}", py);
}

#[test]
fn python_translate_emits_return_for_stop_run() {
    let py = translate_cobol_to_python("STOP RUN");
    assert!(py.contains("return"), "got:\n{}", py);
}

fn translate_cobol_to_python_with_vars(source: &str) -> String {
    let parsed = parser_cobol::parse_program_with_unsupported(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    translate_python::translate_with_vars(&function, &parsed.variables)
}

#[test]
fn vars_python_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/python/vars/program.cob", dir);
    let exp_path = format!("{}/tests/python/vars/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let py = translate_cobol_to_python_with_vars(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "vars fixture mismatch:\n{}\n", py);
}

#[test]
fn arith_python_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/python/arith/program.cob", dir);
    let exp_path = format!("{}/tests/python/arith/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let py = translate_cobol_to_python_with_vars(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "arith fixture mismatch:\n{}\n", py);
}


#[test]
fn if_equals_python_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/python/if_equals/program.cob", dir);
    let exp_path = format!("{}/tests/python/if_equals/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let py = translate_cobol_to_python_with_vars(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "if_equals python fixture mismatch:\n{}\n", py);
}