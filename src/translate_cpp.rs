use crate::ir::*;
use std::fmt::Write;

pub fn translate(function: &Function) -> String {
    translate_with_vars(function, &[])
}

pub fn translate_with_vars(function: &Function, variables: &[VariableDefinition]) -> String {
    let mut out = String::new();
    writeln!(out, "#include <iostream>").unwrap();
    writeln!(out, "#include <string>").unwrap();
    writeln!(out, "#include <sstream>").unwrap();
    writeln!(out, "#include <cmath>").unwrap();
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
                    Literal::Float(f) => {
                        writeln!(out, "{}std::cout << {} << std::endl;", pad, f).unwrap();
                    }
                }
            }
        }
        Statement::Move { source, target } => {
            let target_ident = cpp_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => cpp_ident(v),
            };
            writeln!(out, "{}{} = {};", pad, target_ident, source_expr).unwrap();
        }
        Statement::MoveScaled { source, target, scale, rounded, signed } => {
            let target_ident = cpp_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => cpp_ident(v),
            };
            let abs_expr = if *signed {
                source_expr.clone()
            } else {
                format!("std::fabs({})", source_expr)
            };
            if *scale == 0 {
                if *rounded {
                    writeln!(out, "{}{} = std::round({});", pad, target_ident, abs_expr).unwrap();
                } else {
                    writeln!(out, "{}{} = std::trunc({});", pad, target_ident, abs_expr).unwrap();
                }
            } else {
                let factor = 10f64.powi(*scale as i32);
                if *rounded {
                    writeln!(out, "{}{} = std::trunc({} * {:?} + std::copysign(0.5, {})) / {:?};", pad, target_ident, abs_expr, factor, abs_expr, factor).unwrap();
                } else {
                    writeln!(out, "{}{} = std::trunc({} * {:?}) / {:?};", pad, target_ident, abs_expr, factor, factor).unwrap();
                }
            }
        }
        Statement::MoveRounded { source, target } => {
            let target_ident = cpp_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => cpp_ident(v),
            };
            writeln!(out, "{}{} = {};", pad, target_ident, source_expr).unwrap();
        }
        Statement::Add { target, value } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} += {}.0;", pad, target_ident, value).unwrap();
        }
        Statement::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let lhs = cpp_operand(&condition.left);
            let op = cpp_operator(&condition.operator);
            let rhs = cpp_operand(&condition.right);
            writeln!(out, "{}if ({} {} {}) {{", pad, lhs, op, rhs).unwrap();

            for stmt in then_branch {
                translate_statement(stmt, level + 1, out);
            }

            writeln!(out, "{}}}", pad).unwrap();

            if let Some(else_branch) = else_branch {
                writeln!(out, "{}else {{", pad).unwrap();

                for stmt in else_branch {
                    translate_statement(stmt, level + 1, out);
                }

                writeln!(out, "{}}}", pad).unwrap();
            }
        }
        Statement::Perform { body, .. } => {
            for stmt in body {
                translate_statement(stmt, level, out);
            }
        }
        Statement::Compute { target, expr } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} = {};", pad, target_ident, cpp_expr(expr)).unwrap();
        }
        Statement::Subtract { value, target } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} -= {};", pad, target_ident, cpp_operand(value)).unwrap();
        }
        Statement::Multiply { value, target } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} *= {};", pad, target_ident, cpp_operand(value)).unwrap();
        }
        Statement::Divide { value, target } => {
            let target_ident = cpp_ident(target);
            writeln!(out, "{}{} /= {};", pad, target_ident, cpp_operand(value)).unwrap();
        }
        Statement::Evaluate { value, when_clauses } => {
            let value_ident = cpp_ident(value);
            let mut is_first = true;
            let mut other_body: Option<&Vec<Statement>> = None;
            for clause in when_clauses {
                if clause.condition == "__OTHER__" {
                    other_body = Some(&clause.body);
                    continue;
                }
                let kw = if is_first { "if" } else { "else if" };
                if let Ok(n) = clause.condition.parse::<f64>() {
                    writeln!(out, "{}{} ({} == {:?}) {{", pad, kw, value_ident, n).unwrap();
                } else {
                    writeln!(out, "{}{} ({} == {:?}) {{", pad, kw, value_ident, clause.condition).unwrap();
                }
                for stmt in &clause.body {
                    translate_statement(stmt, level + 1, out);
                }
                writeln!(out, "{}}}", pad).unwrap();
                is_first = false;
            }
            if let Some(ob) = other_body {
                if !is_first {
                    writeln!(out, "{}else {{", pad).unwrap();
                } else {
                    writeln!(out, "{}if (true) {{", pad).unwrap();
                }
                for stmt in ob {
                    translate_statement(stmt, level + 1, out);
                }
                writeln!(out, "{}}}", pad).unwrap();
            }
        }
        Statement::PerformVarying { variable, from, by, until, body } => {
            let var_ident = cpp_ident(variable);
            writeln!(out, "{}{} = {};", pad, var_ident, cpp_expr(from)).unwrap();
            let lhs = cpp_operand(&until.left);
            let op = cpp_operator(&until.operator);
            let rhs = cpp_operand(&until.right);
            writeln!(out, "{}while (!({} {} {})) {{", pad, lhs, op, rhs).unwrap();
            for stmt in body {
                translate_statement(stmt, level + 1, out);
            }
            writeln!(out, "{}{} += {};", indent(level + 1), var_ident, cpp_expr(by)).unwrap();
            writeln!(out, "{}}}", pad).unwrap();
        }
        Statement::PerformUntil { condition, body, .. } => {
            let lhs = cpp_operand(&condition.left);
            let op = cpp_operator(&condition.operator);
            let rhs = cpp_operand(&condition.right);
            writeln!(out, "{}while (!({} {} {})) {{", pad, lhs, op, rhs).unwrap();
            for stmt in body {
                translate_statement(stmt, level + 1, out);
            }
            writeln!(out, "{}}}", pad).unwrap();
        }
        Statement::String { sources, into } => {
            let into_ident = cpp_ident(into);
            let mut parts: Vec<String> = Vec::new();
            for src in sources {
                parts.push(cpp_string_source(src));
            }
            let expr = parts.join(" + ");
            writeln!(out, "{}{} = {};", pad, into_ident, expr).unwrap();
        }
        Statement::Unstring { source, into } => {
            let src_ident = cpp_ident(source);
            writeln!(out, "{}{{", pad).unwrap();
            writeln!(out, "{}    std::istringstream _ss({});", pad, src_ident).unwrap();
            for target in into {
                let target_ident = cpp_ident(target);
                writeln!(out, "{}    std::getline(_ss, {}, ',');", pad, target_ident).unwrap();
            }
            writeln!(out, "{}}}", pad).unwrap();
        }
        Statement::ComputeRounded { target, expr, scale } => {
            let target_ident = cpp_ident(target);
            let expr_str = cpp_expr(expr);
            if *scale == 0 {
                writeln!(out, "{}{} = std::round({});", pad, target_ident, expr_str).unwrap();
            } else {
                let factor = 10f64.powi(*scale as i32);
                writeln!(out, "{}{} = std::round({} * {:?}) / {:?};", pad, target_ident, expr_str, factor, factor).unwrap();
            }
        }
        _ => {
            writeln!(out, "{}// unsupported statement", pad).unwrap();
        }
    }
}


fn cpp_operand(s: &str) -> String {
    if s.parse::<i64>().is_ok() {
        format!("{}.0", s)
    } else {
        cpp_ident(s)
    }
}

fn cpp_operator(op: &str) -> &str {
    match op {
        "=" => "==",
        "<>" => "!=",
        _ => op,
    }
}

fn cpp_string_source(s: &str) -> String {
    let s_trim = s.trim();
    let is_quoted = (s_trim.starts_with("'") && s_trim.ends_with("'"))
        || (s_trim.starts_with("\"") && s_trim.ends_with("\""));
    if is_quoted {
        let inner = &s_trim[1..s_trim.len() - 1];
        format!("{:?}", inner)
    } else {
        cpp_ident(s)
    }
}

fn cpp_expr(expr: &Expression) -> String {
    match expr {
        Expression::Literal(Literal::Int(n)) => format!("{}.0", n),
        Expression::Literal(Literal::Float(n)) => format!("{:?}", n),
        Expression::Literal(Literal::String(s)) => format!("{:?}", s),
        Expression::Variable(v) => cpp_ident(v),
        Expression::Binary { left, operator, right } => {
            format!("({} {} {})", cpp_expr(left), operator, cpp_expr(right))
        }
    }
}