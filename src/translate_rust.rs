use crate::ir::*;
use std::fmt::Write;

pub fn translate_program(program: &Program) -> String {
    let mut out = String::new();

    writeln!(out, "fn main() {{").unwrap();

    for stmt in &program.statements {
        translate_statement(stmt, 1, &mut out);
    }

    writeln!(out, "}}").unwrap();

    out
}

fn indent(level: usize) -> String {
    "    ".repeat(level)
}

fn translate_statement(stmt: &Statement, level: usize, out: &mut String) {
    let pad = indent(level);

    match stmt {
        Statement::NoOp => {}

        Statement::Display { value, variable } => {
            if let Some(var_name) = variable {
                writeln!(out, "{}println!(\"{{}}\", {});", pad, rust_ident(var_name)).unwrap();
            } else {
                match value {
                    Literal::Int(i) => {
                        writeln!(out, "{}println!(\"{{}}\", {});", pad, i).unwrap();
                    }
                    Literal::String(s) => {
                        writeln!(out, "{}println!(\"{}\");", pad, s).unwrap();
                    }
                    Literal::Float(f) => {
                        writeln!(out, "{}println!(\"{{}}\", {});", pad, f).unwrap();
                    }
                }
            }
        }

        Statement::Move { source, target } => {
            let target_ident = rust_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}.to_string()", s),
                Source::Variable(v) => format!("{}.clone()", rust_ident(v)),
            };
            writeln!(out, "{}{} = {};", pad, target_ident, source_expr).unwrap();
        }
        Statement::MoveScaled { source, target, scale, rounded, signed } => {
            let target_ident = rust_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}.to_string()", s),
                Source::Variable(v) => rust_ident(v),
            };
            let abs_expr = if *signed {
                source_expr.clone()
            } else {
                format!("({}).abs()", source_expr)
            };
            if *scale == 0 {
                if *rounded {
                    writeln!(out, "{}{} = ({} + ({}).signum() * 0.5).trunc();", pad, target_ident, abs_expr, abs_expr).unwrap();
                } else {
                    writeln!(out, "{}{} = ({}).trunc();", pad, target_ident, abs_expr).unwrap();
                }
            } else {
                let factor = 10f64.powi(*scale as i32);
                if *rounded {
                    writeln!(out, "{}{} = ({} * {:?} + {}.signum() * 0.5).trunc() / {:?};", pad, target_ident, abs_expr, factor, abs_expr, factor).unwrap();
                } else {
                    writeln!(out, "{}{} = ({} * {:?}).trunc() / {:?};", pad, target_ident, abs_expr, factor, factor).unwrap();
                }
            }
        }
        Statement::MoveRounded { source, target } => {
            let target_ident = rust_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}.0", n),
                Source::LiteralFloat(f) => format!("{:?}", f),
                Source::LiteralString(s) => format!("{:?}.to_string()", s),
                Source::Variable(v) => format!("{}.clone()", rust_ident(v)),
            };
            writeln!(out, "{}{} = {};", pad, target_ident, source_expr).unwrap();
        }
        Statement::Add { target, value } => {
            let target_ident = rust_ident(target);
            writeln!(out, "{}{} += {}.0;", pad, target_ident, value).unwrap();
        }

        Statement::Compute { target, expr } => {
            let target_ident = rust_ident(target);
            writeln!(out, "{}{} = {};", pad, target_ident, rust_expr(expr)).unwrap();
        }
        Statement::Subtract { value, target } => {
            let target_ident = rust_ident(target);
            writeln!(out, "{}{} -= {};", pad, target_ident, rust_operand(value)).unwrap();
        }
        Statement::Multiply { value, target } => {
            let target_ident = rust_ident(target);
            writeln!(out, "{}{} *= {};", pad, target_ident, rust_operand(value)).unwrap();
        }
        Statement::Divide { value, target } => {
            let target_ident = rust_ident(target);
            writeln!(out, "{}{} /= {};", pad, target_ident, rust_operand(value)).unwrap();
        }

        Statement::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let lhs = rust_operand(&condition.left);
            let op = rust_operator(&condition.operator);
            let rhs = rust_operand(&condition.right);
            writeln!(out, "{}if {} {} {} {{", pad, lhs, op, rhs).unwrap();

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

        Statement::PerformUntil { condition, body, .. } => {
            let lhs = rust_operand(&condition.left);
            let op = rust_operator(&condition.operator);
            let rhs = rust_operand(&condition.right);
            writeln!(
                out,
                "{}while !({} {} {}) {{",
                pad, lhs, op, rhs
            )
            .unwrap();

            for stmt in body {
                translate_statement(stmt, level + 1, out);
            }

            writeln!(out, "{}}}", pad).unwrap();
        }

        Statement::Call { program, .. } => {
            writeln!(out, "{}// CALL {}", pad, program).unwrap();
        }

        Statement::StopRun => {
            writeln!(out, "{}return;", pad).unwrap();
        }

        Statement::Evaluate { value, when_clauses } => {
            let value_ident = rust_ident(value);
            let mut is_first = true;
            let mut other_body: Option<&Vec<Statement>> = None;
            for clause in when_clauses {
                if clause.condition == "__OTHER__" {
                    other_body = Some(&clause.body);
                    continue;
                }
                let kw = if is_first { "if" } else { "else if" };
                if let Ok(n) = clause.condition.parse::<f64>() {
                    writeln!(out, "{}{} {} == {:?} {{", pad, kw, value_ident, n).unwrap();
                } else {
                    writeln!(out, "{}{} {} == {:?} {{", pad, kw, value_ident, clause.condition).unwrap();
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
                    writeln!(out, "{}if true {{", pad).unwrap();
                }
                for stmt in ob {
                    translate_statement(stmt, level + 1, out);
                }
                writeln!(out, "{}}}", pad).unwrap();
            }
        }
        Statement::PerformVarying { variable, from, by, until, body } => {
            let var_ident = rust_ident(variable);
            writeln!(out, "{}{} = {};", pad, var_ident, rust_expr(from)).unwrap();
            let lhs = rust_operand(&until.left);
            let op = rust_operator(&until.operator);
            let rhs = rust_operand(&until.right);
            writeln!(out, "{}while !({} {} {}) {{", pad, lhs, op, rhs).unwrap();
            for stmt in body {
                translate_statement(stmt, level + 1, out);
            }
            writeln!(out, "{}{} += {};", indent(level + 1), var_ident, rust_expr(by)).unwrap();
            writeln!(out, "{}}}", pad).unwrap();
        }
        Statement::String { sources, into } => {
            let into_ident = rust_ident(into);
            let mut fmt_args: Vec<String> = Vec::new();
            let mut fmt_str = String::new();
            for src in sources {
                fmt_str.push_str("{}");
                fmt_args.push(rust_string_source(src));
            }
            writeln!(out, "{}{} = format!(\"{}\", {});", pad, into_ident, fmt_str, fmt_args.join(", ")).unwrap();
        }
        Statement::Unstring { source, into } => {
            let src_ident = rust_ident(source);
            writeln!(out, "{}let mut _parts = {}.split(',');", pad, src_ident).unwrap();
            for target in into {
                let target_ident = rust_ident(target);
                writeln!(out, "{}{} = _parts.next().unwrap_or(\"\").to_string();", pad, target_ident).unwrap();
            }
        }
        Statement::ComputeRounded { target, expr, scale } => {
            let target_ident = rust_ident(target);
            let expr_str = rust_expr(expr);
            if *scale == 0 {
                writeln!(out, "{}{} = ({}.signum() * 0.5 + {}).trunc();", pad, target_ident, expr_str, expr_str).unwrap();
            } else {
                let factor = 10f64.powi(*scale as i32);
                writeln!(out, "{}{} = ({} * {:?} + ({}).signum() * 0.5).trunc() / {:?};", pad, target_ident, expr_str, factor, expr_str, factor).unwrap();
            }
        }
        _ => {
            writeln!(out, "{}// Unsupported statement", pad).unwrap();
        }
    }
}
pub fn translate(function: &Function) -> String {
    let mut out = String::new();

    writeln!(out, "fn {}() {{", function.name).unwrap();

    for stmt in &function.body {
        translate_statement(stmt, 1, &mut out);
    }

    writeln!(out, "}}").unwrap();

    out
}

pub fn translate_function(function: &Function) -> String {
    translate(function)
}

pub fn translate_function_with_vars(
    function: &Function,
    variables: &[VariableDefinition],
) -> String {
    let mut out = String::new();
    writeln!(out, "fn {}() {{", function.name).unwrap();
    for v in variables {
        let (ty, default) = match &v.pic {
            Some(PicType::Alpha) => ("String", "String::new()"),
            _ => ("f64", "0.0"),
        };
        let ident = rust_ident(&v.name);
        writeln!(out, "    let mut {}: {} = {};", ident, ty, default).unwrap();
    }
    for stmt in &function.body {
        translate_statement(stmt, 1, &mut out);
    }
    writeln!(out, "}}").unwrap();
    out
}

fn rust_ident(name: &str) -> String {
    name.replace('-', "_")
}


fn rust_operand(s: &str) -> String {
    if s.parse::<i64>().is_ok() {
        format!("{}.0", s)
    } else {
        rust_ident(s)
    }
}

fn rust_operator(op: &str) -> &str {
    match op {
        "=" => "==",
        "<>" => "!=",
        _ => op,
    }
}

fn rust_string_source(s: &str) -> String {
    let s_trim = s.trim();
    let is_quoted = (s_trim.starts_with("'") && s_trim.ends_with("'"))
        || (s_trim.starts_with("\"") && s_trim.ends_with("\""));
    if is_quoted {
        let inner = &s_trim[1..s_trim.len() - 1];
        format!("{:?}", inner)
    } else {
        rust_ident(s)
    }
}

fn rust_expr(expr: &Expression) -> String {
    match expr {
        Expression::Literal(Literal::Int(n)) => format!("{}.0", n),
        Expression::Literal(Literal::Float(n)) => format!("{:?}_f64", n),
        Expression::Literal(Literal::String(s)) => format!("{:?}.to_string()", s),
        Expression::Variable(v) => rust_ident(v),
        Expression::Binary { left, operator, right } => {
            format!("({} {} {})", rust_expr(left), operator, rust_expr(right))
        }
    }
}