// M7.3b — liveness analysis tests.

use loom::cfg::{BasicBlock, ControlFlowGraph};
use loom::dataflow::analyze;
use loom::ir::{Literal, Source, Statement};
use std::collections::HashSet;

fn block(id: usize, stmts: Vec<Statement>, succ: Vec<usize>) -> BasicBlock {
    BasicBlock { id, statements: stmts, successors: succ, idom: None, dom_children: Vec::new(), dominance_frontier: Vec::new() }
}

fn set(vars: &[&str]) -> HashSet<String> {
    vars.iter().map(|s| s.to_string()).collect()
}

#[test]
fn single_block_define_only_has_no_liveness() {
    let cfg = ControlFlowGraph { blocks: vec![block(0, vec![
        Statement::Move { source: Source::Literal(1), target: "X".to_string() },
    ], vec![])] };
    let r = analyze(&cfg);
    assert!(r.live_in[0].is_empty());
    assert!(r.live_out[0].is_empty());
}

#[test]
fn sequential_blocks_carry_liveness_across_boundary() {
    let cfg = ControlFlowGraph { blocks: vec![
        block(0, vec![Statement::Move { source: Source::Literal(1), target: "Y".to_string() }], vec![1]),
        block(1, vec![Statement::Move { source: Source::Variable("Y".to_string()), target: "X".to_string() }], vec![]),
    ] };
    let r = analyze(&cfg);
    assert_eq!(r.live_in[1], set(&["Y"]));
    assert!(r.live_out[1].is_empty());
    assert_eq!(r.live_out[0], set(&["Y"]));
    assert!(r.live_in[0].is_empty());
}

#[test]
fn loop_carried_variable_is_live_across_iterations() {
    let cfg = ControlFlowGraph { blocks: vec![
        block(0, vec![Statement::Move { source: Source::Literal(0), target: "X".to_string() }], vec![1]),
        block(1, vec![Statement::NoOp], vec![2, 3]),
        block(2, vec![Statement::Move { source: Source::Variable("X".to_string()), target: "X".to_string() }], vec![1]),
        block(3, vec![], vec![]),
    ] };
    let r = analyze(&cfg);
    assert!(r.live_in[1].contains("X"));
    assert!(r.live_in[2].contains("X"));
    assert!(!r.live_in[3].contains("X"));
    assert!(r.live_out[0].contains("X"));
    assert!(!r.live_in[0].contains("X"));
}

#[test]
fn display_variable_creates_use() {
    let cfg = ControlFlowGraph { blocks: vec![
        block(0, vec![Statement::Move { source: Source::Literal(100), target: "WS-AMT".to_string() }], vec![1]),
        block(1, vec![Statement::Display { value: Literal::String(String::new()), variable: Some("WS-AMT".to_string()) }], vec![]),
    ] };
    let r = analyze(&cfg);
    assert!(r.live_in[1].contains("WS-AMT"));
    assert!(r.live_out[0].contains("WS-AMT"));
    assert!(!r.live_in[0].contains("WS-AMT"));
}

#[test]
fn compute_expression_creates_uses() {
    use loom::ir::Expression;
    let cfg = ControlFlowGraph { blocks: vec![
        block(0, vec![
            Statement::Move { source: Source::Literal(1), target: "A".to_string() },
            Statement::Move { source: Source::Literal(2), target: "B".to_string() },
        ], vec![1]),
        block(1, vec![Statement::Compute {
            target: "C".to_string(),
            expr: Expression::Binary {
                left: Box::new(Expression::Variable("A".to_string())),
                operator: "+".to_string(),
                right: Box::new(Expression::Variable("B".to_string())),
            },
        }], vec![]),
    ] };
    let r = analyze(&cfg);
    assert!(r.live_in[1].contains("A"));
    assert!(r.live_in[1].contains("B"));
    assert!(r.live_out[0].contains("A"));
    assert!(r.live_out[0].contains("B"));
}

#[test]
fn if_condition_creates_uses() {
    use loom::ir::Condition;
    let cfg = ControlFlowGraph { blocks: vec![
        block(0, vec![Statement::Move { source: Source::Literal(5), target: "FLAG".to_string() }], vec![1]),
        block(1, vec![Statement::If {
            condition: Condition { left: "FLAG".to_string(), operator: "=".to_string(), right: "5".to_string() },
            then_branch: vec![],
            else_branch: None,
        }], vec![]),
    ] };
    let r = analyze(&cfg);
    assert!(r.live_in[1].contains("FLAG"));
    assert!(r.live_out[0].contains("FLAG"));
}