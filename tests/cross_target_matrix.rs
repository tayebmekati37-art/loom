// M6.2 â€” cross-target equivalence matrix.
//
// For each fixture, this proves three things simultaneously:
//   1. Rust output   == expected.txt
//   2. Python output == expected.txt
//   3. C++ output    == expected.txt
//
// And by transitivity (asserted explicitly):
//   4. Rust output   == Python output == C++ output
//
// This is strictly stronger than the per-target pipeline tests: those
// prove each target independently; the matrix proves they agree.

use loom::ir::{Function, VariableDefinition};
use loom::parser_cobol;
use loom::translate_cpp;
use loom::translate_python;
use loom::translate_rust;
use std::process::Command;

fn parse_and_wrap(source: &str) -> (Function, Vec<VariableDefinition>) {
    let parsed = parser_cobol::parse_program_with_unsupported(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    (function, parsed.variables)
}

fn rust_compile_run(code: &str) -> String {
    let full = format!("{}\nfn main() {{ translated_func(); }}\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.rs");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin = tmp.path().join(bin_name);
    std::fs::write(&src, &full).expect("write source");
    let s = Command::new("rustc")
        .arg(&src).arg("-o").arg(&bin)
        .status().expect("rustc must be available");
    assert!(s.success(), "rustc failed:\n{}", full);
    let out = Command::new(&bin).output().expect("run rust binary");
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").trim().to_string()
}

fn python_compile_run(code: &str) -> String {
    let full = format!("{}\nif __name__ == '__main__':\n    translated_func()\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.py");
    std::fs::write(&src, &full).expect("write source");
    let out = Command::new("python")
        .arg(&src)
        .output().expect("python must be on PATH");
    assert!(out.status.success(), "python failed:\n{}", full);
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").trim().to_string()
}

fn cpp_compile_run(code: &str) -> String {
    let full = format!("{}\nint main() {{ translated_func(); return 0; }}\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.cpp");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin = tmp.path().join(bin_name);
    std::fs::write(&src, &full).expect("write source");
    let s = Command::new("g++")
        .arg(&src).arg("-o").arg(&bin).arg("-std=c++17")
        .status().expect("g++ must be on PATH");
    assert!(s.success(), "g++ failed:\n{}", full);
    let out = Command::new(&bin).output().expect("run cpp binary");
    String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n").trim().to_string()
}

fn run_fixture_across_targets(dir: &str) {
    let base = env!("CARGO_MANIFEST_DIR");
    let src = format!("{}/{}/program.cob", base, dir);
    let exp = format!("{}/{}/expected.txt", base, dir);
    let source = std::fs::read_to_string(&src).expect("read program.cob");
    let expected_raw = std::fs::read_to_string(&exp).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();

    let (function, vars) = parse_and_wrap(&source);

    let rust_code = translate_rust::translate_function_with_vars(&function, &vars);
    let rust_out = rust_compile_run(&rust_code);

    let py_code = translate_python::translate_with_vars(&function, &vars);
    let py_out = python_compile_run(&py_code);

    let cpp_code = translate_cpp::translate_with_vars(&function, &vars);
    let cpp_out = cpp_compile_run(&cpp_code);

    assert_eq!(rust_out, expected, "Rust != expected for {}\n--- Rust ---\n{}\n", dir, rust_code);
    assert_eq!(py_out, expected, "Python != expected for {}\n--- Python ---\n{}\n", dir, py_code);
    assert_eq!(cpp_out, expected, "C++ != expected for {}\n--- C++ ---\n{}\n", dir, cpp_code);

    // Explicit matrix check: all three agree with each other
    assert_eq!(rust_out, py_out, "Rust != Python for {}", dir);
    assert_eq!(py_out, cpp_out, "Python != C++ for {}", dir);
}

#[test]
fn hello_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/hello");
}

#[test]
fn pic_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/pic");
}

#[test]
fn if_equals_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/if_equals");
}

#[test]
fn comprehensive_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/comprehensive");
}

#[test]
fn multi_stmt_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/multi_stmt");
}

#[test]
fn string_move_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/string_move");
}

#[test]
fn payroll_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/payroll");
}

#[test]
fn compute_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/compute");
}

#[test]
fn arith_verbs_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/arith_verbs");
}

#[test]
fn expr_rules_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/expr_rules");
}

#[test]
fn evaluate_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/evaluate");
}

#[test]
fn nested_blocks_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/nested_blocks");
}

#[test]
fn perform_varying_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/perform_varying");
}

#[test]
fn perform_until_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/perform_until");
}

#[test]
fn string_op_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/string_op");
}

#[test]
fn unstring_op_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/unstring_op");
}

#[test]
fn float_literals_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/float_literals");
}

#[test]
fn pic_scale_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/pic_scale");
}

#[test]
fn pic_scale_var_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/pic_scale_var");
}

#[test]
fn perform_para_until_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/perform_para_until");
}

#[test]
fn pic_signed_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/pic_signed");
}

#[test]
fn compute_rounded_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/compute_rounded");
}

#[test]
fn pic_integer_trunc_equivalent_across_targets() {
    run_fixture_across_targets("tests/cobol/pic_integer_trunc");
}