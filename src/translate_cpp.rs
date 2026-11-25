use crate::ir::*;
use std::fmt::Write;

pub fn translate(function: &Function) -> String {
    translate_with_vars(function, &[])
}

pub fn translate_with_vars(function: &Function, variables: &[VariableDefinition]) -> String {
    let mut out = String::new();
    writeln!(out, "#include <iostream>").unwrap();
    writeln!(out, "#include <string>").unwrap();
    writeln!(out).unwrap();
    writeln!(out, "void {}() {{", function.name).unwrap();
    for v in variables {
        let (ty, default) = match &v.pic {
            Some(PicType::Alpha) => ("std::string", "std::string()"),
            _ => ("double", "0.0"),
        };
        writeln!(out, "    {} {} = {};", ty, cpp_ident(&v.name), default).unwrap();
    }
    for stmt in &function.body {
        translate_statement(stmt, 1, &mut out);
    }
    writeln!(out, "}}").unwrap();
    out
}

fn indent(level: usize) -> String {
    "    ".repeat(level)
}

fn cpp_ident(name: &str) -> String {
    name.replace('-', "_")
}

fn translate_statement(stmt: &Statement, level: usize, out: &mut String) {
    let pad = indent(level);
    match stmt {
        Statement::NoOp => {}
        Statement::StopRun => {
            writeln!(out, "{}return;", pad).unwrap();
        }
        Statement::Display { value, variable } => {
            if let Some(var_name) = variable {
                writeln!(out, "{}std::cout << {} << std::endl;", pad, cpp_ident(var_name)).unwrap();
            } else {
                match value {
                    Literal::Int(i) => {
                        writeln!(out, "{}std::cout << {} << std::endl;", pad, i).unwrap();
                    }
                    Literal::String(s) => {
                        writeln!(out, "{}std::cout << {:?} << std::endl;", pad, s).unwrap();
                    }
                }
            }
        }
        Statement::Move { source, target } => {
            let target_ident = cpp_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => cpp_ident(v),
            };
            writeln!(out, "{}{} = {};", pad, target_ident, source_expr).unwrap();
        }
        Statement::Add { target, value } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} += {}.0;", pad, target_ident, value).unwrap();
        }
        _ => {
            writeln!(out, "{}// unsupported statement", pad).unwrap();
        }
    }
}