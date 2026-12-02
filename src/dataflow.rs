use crate::cfg::*;
use std::collections::HashSet;

#[derive(Debug)]
pub struct DataFlowResult {
    pub live_in: Vec<HashSet<String>>,
    pub live_out: Vec<HashSet<String>>,
}

impl DataFlowResult {
    pub fn new(blocks: usize) -> Self {
        Self { live_in: vec![HashSet::new(); blocks], live_out: vec![HashSet::new(); blocks] }
    }
}

pub fn analyze(cfg: &ControlFlowGraph) -> DataFlowResult {
    let n = cfg.blocks.len();
    let mut r = DataFlowResult::new(n);
    if n == 0 { return r; }
    let ud: Vec<(HashSet<String>, HashSet<String>)> = cfg.blocks.iter().map(compute_use_def).collect();
    let succ: Vec<Vec<usize>> = cfg.blocks.iter().map(|b| b.successors.clone()).collect();
    let mut ch = true;
    let mut it = 0usize;
    while ch {
        ch = false;
        it += 1;
        if it > n + 4 { break; }
        for b in (0..n).rev() {
            let (u, d) = &ud[b];
            let mut lo: HashSet<String> = HashSet::new();
            for &s in &succ[b] { if s < n { for v in &r.live_in[s] { lo.insert(v.clone()); } } }
            let mut li: HashSet<String> = u.clone();
            for v in &lo { if !d.contains(v) { li.insert(v.clone()); } }
            if lo != r.live_out[b] { r.live_out[b] = lo; ch = true; }
            if li != r.live_in[b] { r.live_in[b] = li; ch = true; }
        }
    }
    r
}

fn compute_use_def(b: &BasicBlock) -> (HashSet<String>, HashSet<String>) {
    let mut u: HashSet<String> = HashSet::new();
    let mut d: HashSet<String> = HashSet::new();
    for s in &b.statements {
        match s {
            crate::ir::Statement::Move { source, target } => {
                if let crate::ir::Source::Variable(v) = source { if !d.contains(v) { u.insert(v.clone()); } }
                d.insert(target.clone());
            }
            crate::ir::Statement::Compute { target, expr } => { collect(expr, &d, &mut u); d.insert(target.clone()); }
            crate::ir::Statement::Add { target, .. } => { d.insert(target.clone()); }
            crate::ir::Statement::Subtract { value, target } | crate::ir::Statement::Multiply { value, target } | crate::ir::Statement::Divide { value, target } => {
                if value.parse::<i64>().is_err() && !d.contains(value) { u.insert(value.clone()); }
                d.insert(target.clone());
            }
            crate::ir::Statement::Display { variable: Some(n), .. } => { if !d.contains(n) { u.insert(n.clone()); } }
            crate::ir::Statement::If { condition, .. } => {
                if condition.left.parse::<i64>().is_err() && !d.contains(&condition.left) { u.insert(condition.left.clone()); }
                if condition.right.parse::<i64>().is_err() && !d.contains(&condition.right) { u.insert(condition.right.clone()); }
            }
            _ => {}
        }
    }
    (u, d)
}

fn collect(e: &crate::ir::Expression, d: &HashSet<String>, u: &mut HashSet<String>) {
    match e {
        crate::ir::Expression::Variable(n) => { if !d.contains(n) { u.insert(n.clone()); } }
        crate::ir::Expression::Binary { left, right, .. } => { collect(left, d, u); collect(right, d, u); }
        _ => {}
    }
}
