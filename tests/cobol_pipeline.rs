// M3.1 â€” end-to-end COBOL -> Rust pipeline tests.
//
// These tests are the project's first proof that a COBOL source file
// flows all the way through:
//
//   parser_cobol::parse_program
//   -> translate_rust::translate_function
//   -> rustc compile
//   -> run binary
//   -> stdout compared to expected.txt
//
// Any regression in parse, translate, or codegen that breaks the
// literal-DISPLAY + STOP-RUN subset is caught here.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_python;
use loom::translate_rust;
use std::process::Command;

fn translate_cobol_to_rust(source: &str) -> String {
    let parsed = parser_cobol::parse_program_with_unsupported(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    translate_rust::translate_function_with_vars(&function, &parsed.variables)
}

fn compile_and_run(rust_code: &str) -> String {
    // Wrap the translated function so the produced binary has an entry point.
    let full = format!("{}\nfn main() {{ translated_func(); }}\n", rust_code);

    let tmp = tempfile::tempdir().expect("create tempdir");
    let src_path = tmp.path().join("program.rs");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin_path = tmp.path().join(bin_name);

    std::fs::write(&src_path, &full).expect("write generated source");

    let compile_status = Command::new("rustc")
        .arg(&src_path)
        .arg("-o")
        .arg(&bin_path)
        .status()
        .expect("rustc must be available (cargo test implies rustc is installed)");
    assert!(
        compile_status.success(),
        "rustc failed to compile generated code:\n{}",
        full
    );

    let output = Command::new(&bin_path).output().expect("run compiled binary");
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n").trim().to_string()
}

#[test]
fn hello_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/hello/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/hello/expected.txt", dir);

    let source = std::fs::read_to_string(&cob_path).expect("read hello/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read hello/expected.txt")
        .trim()
        .to_string();

    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);

    assert_eq!(
        stdout, expected,
        "output mismatch.\nGenerated Rust:\n{}\n", rust
    );
}

#[test]
fn display_strips_quotes() {
    let rust = translate_cobol_to_rust("DISPLAY 'HELLO'");
    assert!(
        rust.contains(r#"println!("HELLO")"#),
        "expected `println!(\"HELLO\")` in output; got:\n{}",
        rust
    );
    assert!(
        !rust.contains("'HELLO'"),
        "single quotes were not stripped; got:\n{}",
        rust
    );
}

#[test]
fn stop_run_emits_return() {
    let rust = translate_cobol_to_rust("STOP RUN");
    assert!(
        rust.contains("return;"),
        "expected `return;` for STOP RUN; got:\n{}",
        rust
    );
}


#[test]
fn pic_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected = std::fs::read_to_string(&exp_path).expect("read expected.txt")
        .trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "pic fixture mismatch:\n{}\n", rust);
}

#[test]
fn move_literal_emits_assignment() {
    let rust = translate_cobol_to_rust("MOVE 42 TO WS-NUM");
    assert!(rust.contains("WS_NUM = 42.0;"), "got:\n{}", rust);
}

#[test]
fn display_variable_emits_value() {
    let rust = translate_cobol_to_rust("DISPLAY WS-NUM");
    assert!(rust.contains("WS_NUM"), "got:\n{}", rust);
}


#[test]
fn perform_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected = std::fs::read_to_string(&exp_path).expect("read expected.txt")
        .trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "perform fixture mismatch:\n{}\n", rust);
}

#[test]
fn perform_resolves_paragraph_body() {
    let src = "PERFORM CALC\nSTOP RUN.\nCALC.\nDISPLAY 'HI'";
    let rust = translate_cobol_to_rust(src);
    assert!(
        rust.contains(r#"println!("HI")"#),
        "paragraph not inlined; got:\n{}", rust
    );
}


#[test]
fn if_equals_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/if_equals/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/if_equals/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected = std::fs::read_to_string(&exp_path).expect("read expected.txt")
        .trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "if_equals fixture mismatch:\n{}\n", rust);
}

#[test]
fn string_move_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/string_move/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/string_move/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected = std::fs::read_to_string(&exp_path).expect("read expected.txt").trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "string_move fixture mismatch:\n{}\n", rust);
}

#[test]
fn payroll_cobol_fixture_translates_and_runs() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/payroll/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/payroll/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read program.cob");
    let expected = std::fs::read_to_string(&exp_path).expect("read expected.txt").trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "payroll fixture mismatch:\n{}\n", rust);
}


// --- M16: COBOL arithmetic (COMPUTE + ADD/SUBTRACT/MULTIPLY/DIVIDE) ---

fn translate_cobol_to_python(source: &str) -> String {
    let parsed = parser_cobol::parse_program_with_unsupported(source)
        .expect("COBOL parse must succeed");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    translate_python::translate_with_vars(&function, &parsed.variables)
}

fn run_python(python_code: &str) -> String {
    let full = format!("{}\n\ntranslated_func()\n", python_code);
    let tmp = tempfile::tempdir().expect("create tempdir");
    let src_path = tmp.path().join("program.py");
    std::fs::write(&src_path, &full).expect("write generated source");
    let output = Command::new("python")
        .arg(&src_path)
        .output()
        .expect("python must be available");
    assert!(
        output.status.success(),
        "python failed:\n{}\nstderr:\n{}",
        full,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n").trim().to_string()
}

#[test]
fn compute_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/compute/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/compute/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read compute/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read compute/expected.txt").trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "compute Rust mismatch:\n{}\n", rust);
}

#[test]
fn compute_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/compute/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/compute/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read compute/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read compute/expected.txt").trim().to_string();
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "compute Python mismatch:\n{}\n", py);
}

#[test]
fn arith_verbs_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/arith_verbs/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/arith_verbs/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read arith_verbs/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read arith_verbs/expected.txt").trim().to_string();
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "arith_verbs Rust mismatch:\n{}\n", rust);
}

#[test]
fn arith_verbs_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/arith_verbs/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/arith_verbs/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read arith_verbs/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read arith_verbs/expected.txt").trim().to_string();
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "arith_verbs Python mismatch:\n{}\n", py);
}


// --- M17: expression parser correctness ---

#[test]
fn expr_rules_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/expr_rules/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/expr_rules/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read expr_rules/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read expr_rules/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "expr_rules Rust mismatch:\n{}\n", rust);
}

#[test]
fn expr_rules_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/expr_rules/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/expr_rules/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read expr_rules/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read expr_rules/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "expr_rules Python mismatch:\n{}\n", py);
}


// --- M18: EVALUATE ---

#[test]
fn evaluate_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/evaluate/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/evaluate/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read evaluate/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read evaluate/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "evaluate Rust mismatch:\n{}\n", rust);
}

#[test]
fn evaluate_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/evaluate/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/evaluate/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read evaluate/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read evaluate/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "evaluate Python mismatch:\n{}\n", py);
}


// --- M19: nested blocks (IF/EVALUATE/PERFORM + ELSE) ---

#[test]
fn nested_blocks_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/nested_blocks/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/nested_blocks/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read nested_blocks/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read nested_blocks/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "nested_blocks Rust mismatch:\n{}\n", rust);
}

#[test]
fn nested_blocks_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/nested_blocks/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/nested_blocks/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read nested_blocks/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read nested_blocks/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "nested_blocks Python mismatch:\n{}\n", py);
}


// --- M20: PERFORM VARYING ---

#[test]
fn perform_varying_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_varying/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_varying/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_varying/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_varying/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "perform_varying Rust mismatch:\n{}\n", rust);
}

#[test]
fn perform_varying_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_varying/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_varying/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_varying/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_varying/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "perform_varying Python mismatch:\n{}\n", py);
}


// --- M21: PERFORM UNTIL ---

#[test]
fn perform_until_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_until/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_until/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_until/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_until/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "perform_until Rust mismatch:\n{}\n", rust);
}

#[test]
fn perform_until_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_until/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_until/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_until/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_until/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "perform_until Python mismatch:\n{}\n", py);
}


// --- M22: STRING / UNSTRING ---

#[test]
fn string_op_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/string_op/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/string_op/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read string_op/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read string_op/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "string_op Rust mismatch:\n{}\n", rust);
}

#[test]
fn string_op_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/string_op/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/string_op/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read string_op/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read string_op/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "string_op Python mismatch:\n{}\n", py);
}

#[test]
fn unstring_op_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/unstring_op/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/unstring_op/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read unstring_op/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read unstring_op/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "unstring_op Rust mismatch:\n{}\n", rust);
}

#[test]
fn unstring_op_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/unstring_op/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/unstring_op/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read unstring_op/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read unstring_op/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "unstring_op Python mismatch:\n{}\n", py);
}


// --- M23: decimal + negative literals ---

#[test]
fn float_literals_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/float_literals/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/float_literals/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read float_literals/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read float_literals/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "float_literals Rust mismatch:\n{}\n", rust);
}

#[test]
fn float_literals_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/float_literals/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/float_literals/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read float_literals/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read float_literals/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "float_literals Python mismatch:\n{}\n", py);
}


// --- M24: PIC S/V (scale + truncation) ---

#[test]
fn pic_scale_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_scale/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_scale/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_scale/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_scale/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "pic_scale Rust mismatch:\n{}\n", rust);
}

#[test]
fn pic_scale_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_scale/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_scale/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_scale/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_scale/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "pic_scale Python mismatch:\n{}\n", py);
}


// --- M25: variable-source truncation + ROUNDED ---

#[test]
fn pic_scale_var_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_scale_var/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_scale_var/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_scale_var/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_scale_var/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "pic_scale_var Rust mismatch:\n{}\n", rust);
}

#[test]
fn pic_scale_var_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_scale_var/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_scale_var/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_scale_var/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_scale_var/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "pic_scale_var Python mismatch:\n{}\n", py);
}


// --- M26: PERFORM <para> UNTIL <cond> ---

#[test]
fn perform_para_until_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_para_until/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_para_until/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_para_until/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_para_until/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "perform_para_until Rust mismatch:\n{}\n", rust);
}

#[test]
fn perform_para_until_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/perform_para_until/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/perform_para_until/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read perform_para_until/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read perform_para_until/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "perform_para_until Python mismatch:\n{}\n", py);
}


// --- M27: PIC S sign extraction + unsigned abs ---

#[test]
fn pic_signed_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_signed/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_signed/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_signed/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_signed/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "pic_signed Rust mismatch:\n{}\n", rust);
}

#[test]
fn pic_signed_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_signed/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_signed/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_signed/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_signed/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "pic_signed Python mismatch:\n{}\n", py);
}


// --- M28: COMPUTE ROUNDED ---

#[test]
fn compute_rounded_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/compute_rounded/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/compute_rounded/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read compute_rounded/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read compute_rounded/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "compute_rounded Rust mismatch:\n{}\n", rust);
}

#[test]
fn compute_rounded_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/compute_rounded/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/compute_rounded/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read compute_rounded/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read compute_rounded/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "compute_rounded Python mismatch:\n{}\n", py);
}


// --- M29: PIC integer (scale=0) truncation ---

#[test]
fn pic_integer_trunc_cobol_rust_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_integer_trunc/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_integer_trunc/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_integer_trunc/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_integer_trunc/expected.txt").trim().replace("\r\n", "\n");
    let rust = translate_cobol_to_rust(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "pic_integer_trunc Rust mismatch:\n{}\n", rust);
}

#[test]
fn pic_integer_trunc_cobol_python_target_matches_expected() {
    let dir = env!("CARGO_MANIFEST_DIR");
    let cob_path = format!("{}/tests/cobol/pic_integer_trunc/program.cob", dir);
    let exp_path = format!("{}/tests/cobol/pic_integer_trunc/expected.txt", dir);
    let source = std::fs::read_to_string(&cob_path).expect("read pic_integer_trunc/program.cob");
    let expected = std::fs::read_to_string(&exp_path)
        .expect("read pic_integer_trunc/expected.txt").trim().replace("\r\n", "\n");
    let py = translate_cobol_to_python(&source);
    let stdout = run_python(&py);
    assert_eq!(stdout, expected, "pic_integer_trunc Python mismatch:\n{}\n", py);
}
