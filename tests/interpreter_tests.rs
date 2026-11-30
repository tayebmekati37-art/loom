// M7.1 — interpreter tests for DISPLAY variable lookup.
//
// Prior to M7.1 the interpreter's Display arm used `value, ..` and
// ignored the variable field entirely, so DISPLAY <var> printed an
// empty line. M7.1 fixed that and added an output buffer accessible
// via Interpreter::output().

use loom::interpreter::Interpreter;
use loom::ir::{Condition, Function, Literal, Source, Statement};
use std::collections::HashMap;

fn run_stmts(
    stmts: Vec<Statement>,
    inputs: HashMap<String, i64>,
) -> (HashMap<String, i64>, Vec<String>) {
    let func = Function { name: "f".to_string(), body: stmts };
    let mut interp = Interpreter::new();
    interp.add_function(func);
    let vars = interp.run("f", inputs);
    let out = interp.output().to_vec();
    (vars, out)
}

#[test]
fn display_literal_string() {
    let (_, out) = run_stmts(
        vec![Statement::Display { value: Literal::String("HELLO".to_string()), variable: None }],
        HashMap::new(),
    );
    assert_eq!(out, vec!["HELLO".to_string()]);
}

#[test]
fn display_literal_int() {
    let (_, out) = run_stmts(
        vec![Statement::Display { value: Literal::Int(42), variable: None }],
        HashMap::new(),
    );
    assert_eq!(out, vec!["42".to_string()]);
}

#[test]
fn display_variable_looks_up_value() {
    let (vars, out) = run_stmts(
        vec![
            Statement::Move { source: Source::Literal(100), target: "WS-AMOUNT".to_string() },
            Statement::Display { value: Literal::String(String::new()), variable: Some("WS-AMOUNT".to_string()) },
        ],
        HashMap::new(),
    );
    assert_eq!(vars.get("WS-AMOUNT"), Some(&100));
    assert_eq!(out, vec!["100".to_string()]);
}

#[test]
fn display_variable_after_arithmetic() {
    let (vars, out) = run_stmts(
        vec![
            Statement::Move { source: Source::Literal(10), target: "X".to_string() },
            Statement::Add { target: "X".to_string(), value: 5 },
            Statement::Display { value: Literal::String(String::new()), variable: Some("X".to_string()) },
        ],
        HashMap::new(),
    );
    assert_eq!(vars.get("X"), Some(&15));
    assert_eq!(out, vec!["15".to_string()]);
}

#[test]
fn display_undeclared_variable_is_zero() {
    let (_, out) = run_stmts(
        vec![Statement::Display { value: Literal::String(String::new()), variable: Some("MISSING".to_string()) }],
        HashMap::new(),
    );
    assert_eq!(out, vec!["0".to_string()]);
}

#[test]
fn output_is_cleared_between_runs() {
    let func = Function {
        name: "f".to_string(),
        body: vec![Statement::Display { value: Literal::String("X".to_string()), variable: None }],
    };
    let mut interp = Interpreter::new();
    interp.add_function(func);
    interp.run("f", HashMap::new());
    let out1 = interp.output().to_vec();
    interp.run("f", HashMap::new());
    let out2 = interp.output().to_vec();
    assert_eq!(out1, vec!["X".to_string()]);
    assert_eq!(out2, vec!["X".to_string()]);
}

#[test]
fn if_conditional_takes_then_branch() {
    let (vars, out) = run_stmts(
        vec![
            Statement::Move { source: Source::Literal(5), target: "X".to_string() },
            Statement::If {
                condition: Condition { left: "X".to_string(), operator: "=".to_string(), right: "5".to_string() },
                then_branch: vec![Statement::Display { value: Literal::String("FIVE".to_string()), variable: None }],
                else_branch: Some(vec![Statement::Display { value: Literal::String("OTHER".to_string()), variable: None }]),
            },
        ],
        HashMap::new(),
    );
    assert_eq!(vars.get("X"), Some(&5));
    assert_eq!(out, vec!["FIVE".to_string()]);
}

#[test]
fn if_conditional_takes_else_branch() {
    let (_, out) = run_stmts(
        vec![
            Statement::Move { source: Source::Literal(5), target: "X".to_string() },
            Statement::If {
                condition: Condition { left: "X".to_string(), operator: "=".to_string(), right: "99".to_string() },
                then_branch: vec![Statement::Display { value: Literal::String("FIVE".to_string()), variable: None }],
                else_branch: Some(vec![Statement::Display { value: Literal::String("OTHER".to_string()), variable: None }]),
            },
        ],
        HashMap::new(),
    );
    assert_eq!(out, vec!["OTHER".to_string()]);
}

#[test]
fn multiple_displays_accumulate_in_order() {
    let (_, out) = run_stmts(
        vec![
            Statement::Move { source: Source::Literal(7), target: "X".to_string() },
            Statement::Display { value: Literal::String("first".to_string()), variable: None },
            Statement::Display { value: Literal::String(String::new()), variable: Some("X".to_string()) },
            Statement::Display { value: Literal::Int(99), variable: None },
        ],
        HashMap::new(),
    );
    assert_eq!(out, vec!["first".to_string(), "7".to_string(), "99".to_string()]);
}