// M6.1 — negative tests for unsupported COBOL constructs.
//
// These tests lock in the "honest failure" contract:
//   - Truly unknown statements must return Err from the parser.
//   - Known-but-unsupported constructs must be represented explicitly
//     (either as Statement variants the translator emits comments for,
//     or as UnsupportedRecord entries).
//
// This ensures that as the COBOL subset grows, these currently-failing
// inputs are handled deliberately, not accidentally.

use loom::ir::Function;
use loom::parser_cobol;
use loom::translate_rust;

#[test]
fn unknown_statement_bails() {
    let r = parser_cobol::parse_program_with_unsupported("FOOBAR BAZ");
    assert!(r.is_err(), "unknown statement should return Err; got Ok");
}

#[test]
fn subtract_bails() {
    let r = parser_cobol::parse_program_with_unsupported("SUBTRACT 1 FROM X");
    assert!(r.is_err(), "SUBTRACT not implemented; parser must Err");
}

#[test]
fn multiply_bails() {
    let r = parser_cobol::parse_program_with_unsupported("MULTIPLY 3 BY X");
    assert!(r.is_err(), "MULTIPLY not supported; parser must Err");
}

#[test]
fn divide_bails() {
    let r = parser_cobol::parse_program_with_unsupported("DIVIDE 2 INTO X");
    assert!(r.is_err(), "DIVIDE not supported; parser must Err");
}

#[test]
fn exec_sql_parses_but_translator_emits_unsupported_comment() {
    let src = "EXEC SQL SELECT 1 END-EXEC";
    let parsed = parser_cobol::parse_program_with_unsupported(src)
        .expect("EXEC SQL is parsed as Statement::ExecSql");
    let f = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    let rust = translate_rust::translate(&f);
    assert!(
        rust.contains("// Unsupported statement"),
        "EXEC SQL should translate to unsupported comment; got:\n{}", rust
    );
}

#[test]
fn compute_parses_but_translator_emits_comment() {
    let src = "COMPUTE X = 1 + 2";
    let parsed = parser_cobol::parse_program_with_unsupported(src)
        .expect("COMPUTE is parsed as Statement::Compute");
    let f = Function {
        name: "translated_func".to_string(),
        body: parsed.statements,
    };
    let rust = translate_rust::translate(&f);
    assert!(
        rust.contains("// COMPUTE"),
        "COMPUTE should translate to a comment; got:\n{}", rust
    );
}

#[test]
fn bad_add_numeric_records_unsupported() {
    let parsed = parser_cobol::parse_program_with_unsupported("ADD ABC TO X")
        .expect("parse should accept (and record UnsupportedRecord)");
    assert!(
        parsed.unsupported.iter().any(|u| u.kind == "bad_numeric"),
        "expected bad_numeric UnsupportedRecord; got: {:?}",
        parsed.unsupported
    );
}

#[test]
fn valid_program_has_no_unsupported_records() {
    let parsed = parser_cobol::parse_program_with_unsupported("DISPLAY 'OK'")
        .expect("simple DISPLAY should parse cleanly");
    assert!(
        parsed.unsupported.is_empty(),
        "valid program should have no UnsupportedRecords; got: {:?}",
        parsed.unsupported
    );
}