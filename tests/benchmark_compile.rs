// M6.3 — compilation-time measurements.
//
// All tests here are #[ignore]-gated because each invokes a real
// external compiler (rustc, python -m py_compile, or g++). They are
// slow (2-15 s per run) and not suitable for the default test suite.
//
// Run explicitly:
//
//     cargo test --release --test benchmark_compile -- --ignored --nocapture
//
// These print wall-clock compilation times for a single fixture. See
// docs/M6_BENCHMARK_METHODOLOGY.md for how to interpret the numbers.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_cpp;
use loom::translate_python;
use loom::translate_rust;
use std::process::Command;
use std::time::Instant;

fn load_comprehensive() -> (Function, Vec<loom::ir::VariableDefinition>) {
    let base = env!("CARGO_MANIFEST_DIR");
    let path = format!("{}/tests/cobol/comprehensive/program.cob", base);
    let source = std::fs::read_to_string(&path).expect("read comprehensive fixture");
    let parsed = parser_cobol::parse_program_with_unsupported(&source).expect("parse");
    let function = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    (function, parsed.variables)
}

#[test]
#[ignore]
fn compile_time_rust() {
    let (f, vars) = load_comprehensive();
    let code = translate_rust::translate_function_with_vars(&f, &vars);
    let full = format!("{}\nfn main() {{ translated_func(); }}\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.rs");
    let bin = tmp.path().join(if cfg!(windows) { "p.exe" } else { "p" });
    std::fs::write(&src, &full).expect("write source");

    let t = Instant::now();
    let status = Command::new("rustc")
        .arg(&src).arg("-o").arg(&bin)
        .status().expect("rustc must be available");
    let elapsed = t.elapsed();
    assert!(status.success(), "rustc failed");

    println!();
    println!("Compile time: Rust (comprehensive fixture)");
    println!("  rustc -o <bin>: {:?}", elapsed);
    println!("  source size:    {} bytes", full.len());
}

#[test]
#[ignore]
fn compile_time_python() {
    let (f, vars) = load_comprehensive();
    let code = translate_python::translate_with_vars(&f, &vars);
    let full = format!("{}\nif __name__ == '__main__':\n    translated_func()\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.py");
    std::fs::write(&src, &full).expect("write source");

    let t = Instant::now();
    let status = Command::new("python")
        .arg("-m").arg("py_compile").arg(&src)
        .status().expect("python must be available");
    let elapsed = t.elapsed();
    assert!(status.success(), "python -m py_compile failed");

    println!();
    println!("Compile time: Python (comprehensive fixture)");
    println!("  python -m py_compile: {:?}", elapsed);
    println!("  source size:          {} bytes", full.len());
}

#[test]
#[ignore]
fn compile_time_cpp() {
    let (f, vars) = load_comprehensive();
    let code = translate_cpp::translate_with_vars(&f, &vars);
    let full = format!("{}\nint main() {{ translated_func(); return 0; }}\n", code);
    let tmp = tempfile::tempdir().expect("tempdir");
    let src = tmp.path().join("program.cpp");
    let bin = tmp.path().join(if cfg!(windows) { "p.exe" } else { "p" });
    std::fs::write(&src, &full).expect("write source");

    let t = Instant::now();
    let status = Command::new("g++")
        .arg(&src).arg("-o").arg(&bin).arg("-std=c++17")
        .status().expect("g++ must be available");
    let elapsed = t.elapsed();
    assert!(status.success(), "g++ failed");

    println!();
    println!("Compile time: C++ (comprehensive fixture)");
    println!("  g++ -std=c++17: {:?}", elapsed);
    println!("  source size:    {} bytes", full.len());
}