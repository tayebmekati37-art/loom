use crate::ir::*;
use std::fmt::Write;

pub fn translate(function: &Function) -> String {
    let mut out = String::new();
    writeln!(out, "def {}():", function.name).unwrap();
    if function.body.is_empty() {
        writeln!(out, "    pass").unwrap();
        return out;
    }
    for stmt in &function.body {
        translate_statement(stmt, 1, &mut out);
    }
    out
}

pub fn translate_with_vars(function: &Function, variables: &[VariableDefinition]) -> String {
    let mut out = String::new();
    writeln!(out, "def {}():", function.name).unwrap();
    if variables.is_empty() && function.body.is_empty() {
        writeln!(out, "    pass").unwrap();
        return out;
    }
    for v in variables {
        let default = match &v.pic {
            Some(PicType::Alpha) => "\"\"",
            _ => "0.0",
        };
        writeln!(out, "    {} = {}", python_ident(&v.name), default).unwrap();
    }
    for stmt in &function.body {
        translate_statement(stmt, 1, &mut out);
    }
    out
}

fn indent(level: usize) -> String {
    "    ".repeat(level)
}

fn python_ident(name: &str) -> String {
    name.replace('-', "_")
}

fn translate_statement(stmt: &Statement, level: usize, out: &mut String) {
    let pad = indent(level);
    match stmt {
        Statement::NoOp => {}
        Statement::StopRun => {
            writeln!(out, "{}return", pad).unwrap();
        }
        Statement::Display { value, variable } => {
            if let Some(var_name) = variable {
                writeln!(out, "{}print({})", pad, python_ident(var_name)).unwrap();
            } else {
                match value {
                    Literal::Int(i) => {
                        writeln!(out, "{}print({})", pad, i).unwrap();
                    }
                    Literal::String(s) => {
                        writeln!(out, "{}print({:?})", pad, s).unwrap();
                    }
                }
            }
        }
        _ => {
            writeln!(out, "{}# unsupported statement", pad).unwrap();
        }
    }
}