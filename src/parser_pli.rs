use crate::ir::{Literal, ParsedProgram, PicType, Source, Statement, UnsupportedRecord, VariableDefinition};
use std::collections::HashSet;

pub fn parse_program(input: &str) -> Result<Vec<Statement>, anyhow::Error> {
    parse_program_with_vars(input).map(|p| p.statements)
}

pub fn parse_program_with_vars(input: &str) -> Result<ParsedProgram, anyhow::Error> {
    let input = input.trim_start_matches('\u{feff}');
    let mut statements = Vec::new();
    let mut variables: Vec<VariableDefinition> = Vec::new();
    let mut var_names: HashSet<String> = HashSet::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() { continue; }
        let line = line.trim_end_matches(';');
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.is_empty() { continue; }
        if let Some(eq_pos) = line.find('=') {
            let left = line[..eq_pos].trim();
            let right = line[eq_pos + 1..].trim();
            if var_names.insert(left.to_string()) {
                variables.push(mk_var(left.to_string()));
            }
            if let Some(plus_pos) = right.find('+') {
                let left_op = right[..plus_pos].trim();
                let right_op = right[plus_pos + 1..].trim();
                let target = left.to_string();
                if let Ok(value) = left_op.parse::<i64>() {
                    statements.push(Statement::Add { target, value });
                } else if let Ok(value) = right_op.parse::<i64>() {
                    statements.push(Statement::Add { target, value });
                } else {
                    eprintln!("Complex addition ignored: {}", line);
                }
            } else {
                let source = if let Ok(num) = right.parse::<i64>() {
                    Source::Literal(num)
                } else {
                    Source::Variable(right.to_string())
                };
                statements.push(Statement::Move { source, target: left.to_string() });
            }
        } else if tokens.len() >= 3
            && tokens[0].to_uppercase() == "PUT"
            && tokens[1].to_uppercase() == "SKIP"
            && tokens[2].to_uppercase() == "LIST"
        {
            let start = line.find('(').ok_or_else(|| anyhow::anyhow!("Missing '(' in PUT"))?;
            let end = line.rfind(')').ok_or_else(|| anyhow::anyhow!("Missing ')' in PUT"))?;
            let expr = line[start + 1..end].trim();
            let is_bare_ident = !expr.is_empty()
                && expr.chars().next().map_or(false, |c| c.is_ascii_alphabetic())
                && expr.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
            if is_bare_ident && var_names.contains(expr) {
                statements.push(Statement::Display {
                    value: Literal::String(String::new()),
                    variable: Some(expr.to_string()),
                });
            } else if let Ok(n) = expr.parse::<i64>() {
                statements.push(Statement::Display { value: Literal::Int(n), variable: None });
            } else {
                statements.push(Statement::Display { value: Literal::String(expr.to_string()), variable: None });
            }
        } else {
            eprintln!("Ignored PL/I statement: {}", line);
        }
    }
    Ok(ParsedProgram { statements, unsupported: Vec::<UnsupportedRecord>::new(), variables })
}

fn mk_var(name: String) -> VariableDefinition {
    VariableDefinition {
        picture: None,
        name,
        pic: Some(PicType::Numeric { signed: false }),
        occurs: None,
        redefines: None,
        initial_value: None,
        comp_type: None,
        ssa_version: None,
    }
}