// M5.4 — end-to-end COBOL -> C++ pipeline tests.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_cpp;
use std::process::Command;

fn translate_cobol_to_cpp(source: &str) -> String {
    let statements = parser_cobol::parse_program(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: statements,
    };
    translate_cpp::translate(&function)
}

fn compile_and_run(cpp_code: &str) -> String {
    let full = format!("{}\nint main() {{ translated_func(); return 0; }}\n", cpp_code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src_path = tmp.path().join("program.cpp");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin_path = tmp.path().join(bin_name);
    std::fs::write(&src_path, &full).expect("write source");

    let compile_status = Command::new("g++")
        .arg(&src_path)
        .arg("-o")
        .arg(&bin_path)
        .arg("-std=c++17")
        .status()
        .expect("g++ must be on PATH (M5.4 requires g++ 13+)");

    assert!(
        compile_status.success(),
        "g++ failed to compile generated code:\n{}",
        full
    );

    let output = Command::new(&bin_path).output().expect("run compiled binary");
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
    let cpp = translate_cobol_to_cpp(&source);
    let stdout = compile_and_run(&cpp);
    assert_eq!(stdout, expected, "{} mismatch:\n{}\n", subdir, cpp);
}

#[test]
fn hello_cpp_fixture_translates_and_runs() {
    run_fixture("tests/cpp/hello");
}

#[test]
fn two_cpp_fixture_translates_and_runs() {
    run_fixture("tests/cpp/two");
}

#[test]
fn cpp_translate_emits_include_iostream() {
    let cpp = translate_cobol_to_cpp("DISPLAY 'HELLO'");
    assert!(cpp.contains("#include <iostream>"), "got:\n{}", cpp);
    assert!(cpp.contains("std::cout"), "got:\n{}", cpp);
}

#[test]
fn cpp_translate_emits_return_for_stop_run() {
    let cpp = translate_cobol_to_cpp("STOP RUN");
    assert!(cpp.contains("return;"), "got:\n{}", cpp);
}

fn translate_cobol_to_cpp_with_vars(source: &str) -> String {
    let parsed = parser_cobol::parse_program_with_unsupported(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    translate_cpp::translate_with_vars(&function, &parsed.variables)
}

#[test]
fn vars_cpp_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cpp/vars/program.cob", dir);
    let exp_path = format!("{}/tests/cpp/vars/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let cpp = translate_cobol_to_cpp_with_vars(&source);
    let stdout = compile_and_run(&cpp);
    assert_eq!(stdout, expected, "cpp vars fixture mismatch:\n{}\n", cpp);
}

#[test]
fn arith_cpp_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cpp/arith/program.cob", dir);
    let exp_path = format!("{}/tests/cpp/arith/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let cpp = translate_cobol_to_cpp_with_vars(&source);
    let stdout = compile_and_run(&cpp);
    assert_eq!(stdout, expected, "cpp arith fixture mismatch:\n{}\n", cpp);
}


#[test]
fn if_equals_cpp_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cpp/if_equals/program.cob", dir);
    let exp_path = format!("{}/tests/cpp/if_equals/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let cpp = translate_cobol_to_cpp_with_vars(&source);
    let stdout = compile_and_run(&cpp);
    assert_eq!(stdout, expected, "cpp if_equals fixture mismatch:\n{}\n", cpp);
}

#[test]
fn cpp_translate_emits_if_operator_rewrite() {
    let cpp = translate_cobol_to_cpp("IF A = B DISPLAY 'X' END-IF");
    assert!(
        cpp.contains("if (") && cpp.contains("=="),
        "expected `if (A == B)` in output; got:\n{}",
        cpp
    );
}