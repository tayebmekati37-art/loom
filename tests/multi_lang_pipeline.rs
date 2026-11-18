// M4.1 — end-to-end RPG and PL/I pipeline tests.
use loom::ir::Function;
use loom::parser_pli;
use loom::parser_rpg;
use loom::translate_rust;
use std::process::Command;

fn translate_rpg_to_rust(source: &str) -> String {
    let parsed = parser_rpg::parse_program_with_vars(source).expect("RPG parse must succeed");
    let function = Function { name: "translated_func".to_string(), body: parsed.statements };
    translate_rust::translate_function_with_vars(&function, &parsed.variables)
}

fn translate_pli_to_rust(source: &str) -> String {
    let parsed = parser_pli::parse_program_with_vars(source).expect("PL/I parse must succeed");
    let function = Function { name: "translated_func".to_string(), body: parsed.statements };
    translate_rust::translate_function_with_vars(&function, &parsed.variables)
}

fn compile_and_run(rust_code: &str) -> String {
    let full = format!("{}\nfn main() {{ translated_func(); }}\n", rust_code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src_path = tmp.path().join("program.rs");
    let bin_name = if cfg!(windows) { "program.exe" } else { "program" };
    let bin_path = tmp.path().join(bin_name);
    std::fs::write(&src_path, &full).expect("write source");
    let compile_status = Command::new("rustc")
        .arg(&src_path).arg("-o").arg(&bin_path)
        .status().expect("rustc must be available");
    assert!(compile_status.success(), "rustc failed:\n{}", full);
    let output = Command::new(&bin_path).output().expect("run binary");
    // Normalize CRLF to LF so fixtures can be written with either convention
    let raw = String::from_utf8_lossy(&output.stdout).to_string();
    raw.replace("\r\n", "\n").trim().to_string()
}

fn run_fixture(subdir: &str, file: &str, translate: fn(&str) -> String) {
    let dir = env!("CARGO_MANIFEST_DIR");
    let src_path = format!("{}/{}/{}", dir, subdir, file);
    let exp_path = format!("{}/{}/expected.txt", dir, subdir);
    let source = std::fs::read_to_string(&src_path).expect("read source fixture");
    let expected_raw = std::fs::read_to_string(&exp_path).expect("read expected.txt");
    let expected = expected_raw.replace("\r\n", "\n").trim().to_string();
    let rust = translate(&source);
    let stdout = compile_and_run(&rust);
    assert_eq!(stdout, expected, "fixture {} mismatch:\n{}\n", subdir, rust);
}

#[test]
fn rpg_hello_fixture_translates_and_runs() {
    run_fixture("tests/rpg/hello", "program.rpg", translate_rpg_to_rust);
}

#[test]
fn rpg_two_fixture_translates_and_runs() {
    run_fixture("tests/rpg/two", "program.rpg", translate_rpg_to_rust);
}

#[test]
fn pli_hello_fixture_translates_and_runs() {
    run_fixture("tests/pli/hello", "program.pli", translate_pli_to_rust);
}

#[test]
fn pli_number_fixture_translates_and_runs() {
    run_fixture("tests/pli/number", "program.pli", translate_pli_to_rust);
}


#[test]
fn rpg_vars_fixture_translates_and_runs() {
    run_fixture("tests/rpg/vars", "program.rpg", translate_rpg_to_rust);
}

#[test]
fn rpg_arith_fixture_translates_and_runs() {
    run_fixture("tests/rpg/arith", "program.rpg", translate_rpg_to_rust);
}

#[test]
fn pli_vars_fixture_translates_and_runs() {
    run_fixture("tests/pli/vars", "program.pli", translate_pli_to_rust);
}

#[test]
fn pli_arith_fixture_translates_and_runs() {
    run_fixture("tests/pli/arith", "program.pli", translate_pli_to_rust);
}