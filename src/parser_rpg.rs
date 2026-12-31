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
        let code = if line.len() >= 72 { &line[6..72] } else { line };
        let trimmed = code.trim();
        if trimmed.is_empty() { continue; }
        let mut tokens: Vec<&str> = trimmed.split_whitespace().collect();
        if tokens.first() == Some(&"C") { tokens.remove(0); }
        if tokens.is_empty() { continue; }
        let op = tokens[0].to_uppercase();
        let is_display = op == "DSPLY" || op == "DISPLAY";
        let min_tokens = if is_display { 2 } else { 3 };
        if tokens.len() < min_tokens { continue; }
        match op.as_str() {
            "MOVE" => {
                if tokens.len() < 4 || tokens[2].to_uppercase() != "TO" {
                    anyhow::bail!("Invalid MOVE: {}", line);
                }
                let source = if let Ok(num) = tokens[1].parse::<i64>() {
                    Source::Literal(num)
                } else {
                    Source::Variable(tokens[1].to_string())
                };
                let target = tokens[3].to_string();
                if var_names.insert(target.clone()) {
                    variables.push(mk_var(target.clone()));
                }
                statements.push(Statement::Move { source, target });
            }
            "ADD" | "SUB" => {
                if tokens.len() < 4 || tokens[2].to_uppercase() != "TO" {
                    anyhow::bail!("Invalid {}: {}", op, line);
                }
                let value = tokens[1].parse::<i64>()?;
                let target = tokens[3].to_string();
                let signed = if op == "ADD" { value } else { -value };
                if var_names.insert(target.clone()) {
                    variables.push(mk_var(target.clone()));
                }
                statements.push(Statement::Add { target, value: signed });
            }
            "MULT" => {
                eprintln!("MULT not implemented, ignoring: {}", line);
                let c = format!("# MULT {} TO {} not implemented", tokens[1], tokens.get(3).unwrap_or(&""));
                statements.push(Statement::Display { value: Literal::String(c), variable: None });
            }
            "DIV" => {
                eprintln!("DIV not implemented, ignoring: {}", line);
                let c = format!("# DIV {} TO {} not implemented", tokens[1], tokens.get(3).unwrap_or(&""));
                statements.push(Statement::Display { value: Literal::String(c), variable: None });
            }
            "DISPLAY" | "DSPLY" => {
                if tokens.len() < 2 {
                    anyhow::bail!("Invalid DISPLAY: {}", line);
                }
                let text = tokens[1..].join(" ");
                let is_bare_ident = !text.is_empty()
                    && text.chars().next().map_or(false, |c| c.is_ascii_alphabetic())
                    && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
                if is_bare_ident && var_names.contains(&text) {
                    statements.push(Statement::Display {
                        value: Literal::String(String::new()),
                        variable: Some(text),
                    });
                } else if let Ok(n) = text.parse::<i64>() {
                    statements.push(Statement::Display { value: Literal::Int(n), variable: None });
                } else {
                    statements.push(Statement::Display {
                        value: Literal::String(text.trim_matches('\'').to_string()),
                        variable: None,
                    });
                }
            }
            "IF" => { eprintln!("IF not implemented, ignoring: {}", line); }
            _ => eprintln!("Unsupported opcode: {} (ignored)", op),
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