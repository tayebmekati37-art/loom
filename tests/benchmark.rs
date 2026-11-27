// M6.1 — benchmark harness for the parse+translate pipeline.
//
// This is deliberately a test, not a Criterion benchmark:
//   - No new dependencies (keeps Cargo.toml minimal).
//   - Runnable with `cargo test --release --test benchmark -- --nocapture`.
//   - Output is stable, human-readable, and easily diffable between runs.
//   - Correctness-gated timing: if any fixture fails to parse or
//     translate, the test fails outright before we report numbers.
//
// See docs/M6_BENCHMARK_METHODOLOGY.md for the reporting rules.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_cpp;
use loom::translate_python;
use loom::translate_rust;
use std::time::Instant;

fn read_fixture(dir: &str, file: &str) -> String {
    let base = env!("CARGO_MANIFEST_DIR");
    let path = format!("{}/{}/{}", base, dir, file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {}", path, e))
}

fn time_one<F: FnOnce()>(label: &str, f: F) -> u128 {
    let t = Instant::now();
    f();
    let us = t.elapsed().as_micros();
    println!("  {:50} {:>10} us", label, us);
    us
}

#[test]
fn benchmark_cobol_to_rust() {
    println!();
    println!("COBOL -> Rust (parse + translate)");
    let fixtures = [
        ("tests/cobol/hello", "program.cob"),
        ("tests/cobol/pic", "program.cob"),
        ("tests/cobol/perform", "program.cob"),
        ("tests/cobol/if_equals", "program.cob"),
    ];
    let mut total = 0u128;
    for (dir, file) in fixtures {
        let source = read_fixture(dir, file);
        let label = format!("{} ({} bytes)", dir, source.len());
        let us = time_one(&label, || {
            let parsed = parser_cobol::parse_program_with_unsupported(&source)
                .expect("parse");
            let f = Function { name: "translated_func".to_string(), body: parsed.statements };
            let _ = translate_rust::translate_function_with_vars(&f, &parsed.variables);
        });
        total += us;
    }
    println!("  {:50} {:>10} us", "TOTAL", total);
    assert!(total < 5_000_000, "corpus took > 5s ({})", total);
}

#[test]
fn benchmark_cobol_to_python() {
    println!();
    println!("COBOL -> Python (parse + translate)");
    let fixtures = [
        ("tests/cobol/hello", "program.cob"),
        ("tests/cobol/pic", "program.cob"),
    ];
    let mut total = 0u128;
    for (dir, file) in fixtures {
        let source = read_fixture(dir, file);
        let label = format!("{} ({} bytes)", dir, source.len());
        let us = time_one(&label, || {
            let parsed = parser_cobol::parse_program_with_unsupported(&source)
                .expect("parse");
            let f = Function { name: "translated_func".to_string(), body: parsed.statements };
            let _ = translate_python::translate_with_vars(&f, &parsed.variables);
        });
        total += us;
    }
    println!("  {:50} {:>10} us", "TOTAL", total);
    assert!(total < 5_000_000, "corpus took > 5s ({})", total);
}

#[test]
fn benchmark_cobol_to_cpp() {
    println!();
    println!("COBOL -> C++ (parse + translate)");
    let fixtures = [
        ("tests/cobol/hello", "program.cob"),
        ("tests/cobol/pic", "program.cob"),
    ];
    let mut total = 0u128;
    for (dir, file) in fixtures {
        let source = read_fixture(dir, file);
        let label = format!("{} ({} bytes)", dir, source.len());
        let us = time_one(&label, || {
            let parsed = parser_cobol::parse_program_with_unsupported(&source)
                .expect("parse");
            let f = Function { name: "translated_func".to_string(), body: parsed.statements };
            let _ = translate_cpp::translate_with_vars(&f, &parsed.variables);
        });
        total += us;
    }
    println!("  {:50} {:>10} us", "TOTAL", total);
    assert!(total < 5_000_000, "corpus took > 5s ({})", total);
}

#[test]
fn benchmark_environment_record() {
    println!();
    println!("Benchmark environment:");
    println!("  package version: {}", env!("CARGO_PKG_VERSION"));
    println!("  profile: {}", if cfg!(debug_assertions) { "debug" } else { "release" });
    println!("  For comparable numbers, run with --release.");
    println!("  See docs/M6_BENCHMARK_METHODOLOGY.md for reporting rules.");
}