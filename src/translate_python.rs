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
            _ => "0",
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
                    Literal::Float(f) => {
                        writeln!(out, "{}print({})", pad, f).unwrap();
                    }
                }
            }
        }
        Statement::Move { source, target } => {
            let target_ident = python_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}", n),
                Source::LiteralFloat(f) => format!("{}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => python_ident(v),
            };
            writeln!(out, "{}{} = {}", pad, target_ident, source_expr).unwrap();
        }
        Statement::MoveScaled { source, target, scale, rounded, signed } => {
            let target_ident = python_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}", n),
                Source::LiteralFloat(f) => format!("{}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => python_ident(v),
            };
            let abs_expr = if *signed {
                source_expr.clone()
            } else {
                format!("abs({})", source_expr)
            };
            if *scale == 0 {
                if *rounded {
                    writeln!(out, "{}{} = int(({}) + (0.5 if ({}) >= 0 else -0.5))", pad, target_ident, abs_expr, abs_expr).unwrap();
                } else {
                    writeln!(out, "{}{} = int({})", pad, target_ident, abs_expr).unwrap();
                }
            } else {
                let factor = 10i64.pow(*scale);
                if *rounded {
                    writeln!(out, "{}{} = int({} * {} + (0.5 if {} >= 0 else -0.5)) / {}", pad, target_ident, abs_expr, factor, abs_expr, factor).unwrap();
                } else {
                    writeln!(out, "{}{} = int({} * {}) / {}", pad, target_ident, abs_expr, factor, factor).unwrap();
                }
            }
        }
        Statement::MoveRounded { source, target } => {
            let target_ident = python_ident(target);
            let source_expr = match source {
                Source::Literal(n) => format!("{}", n),
                Source::LiteralFloat(f) => format!("{}", f),
                Source::LiteralString(s) => format!("{:?}", s),
                Source::Variable(v) => python_ident(v),
            };
            writeln!(out, "{}{} = {}", pad, target_ident, source_expr).unwrap();
        }
        Statement::Add { target, value } => {
            let target_ident = python_ident(target);
            writeln!(out, "{}{} += {}", pad, target_ident, value).unwrap();
        }
        Statement::If {
            condition,
            then_branch,
            else_branch,
        } => {
            let lhs = py_operand(&condition.left);
            let op = py_operator(&condition.operator);
            let rhs = py_operand(&condition.right);
            writeln!(out, "{}if {} {} {}:", pad, lhs, op, rhs).unwrap();

            if then_branch.is_empty() {
                writeln!(out, "{}    pass", pad).unwrap();
            } else {
                for stmt in then_branch {
                    translate_statement(stmt, level + 1, out);
                }
            }

            if let Some(else_branch) = else_branch {
                writeln!(out, "{}else:", pad).unwrap();

                if else_branch.is_empty() {
                    writeln!(out, "{}    pass", pad).unwrap();
                } else {
                    for stmt in else_branch {
                        translate_statement(stmt, level + 1, out);
                    }
                }
            }
        }
        Statement::Perform { body, .. } => {
            for stmt in body {
                translate_statement(stmt, level, out);
            }
        }
        Statement::Compute { target, expr } => {
            let target_ident = python_ident(target);
            writeln!(out, "{}{} = {}", pad, target_ident, py_expr(expr)).unwrap();
        }
        Statement::Subtract { value, target } => {
            let target_ident = python_ident(target);
            writeln!(out, "{}{} -= {}", pad, target_ident, py_operand(value)).unwrap();
        }
        Statement::Multiply { value, target } => {
            let target_ident = python_ident(target);
            writeln!(out, "{}{} *= {}", pad, target_ident, py_operand(value)).unwrap();
        }
        Statement::Divide { value, target } => {
            let target_ident = python_ident(target);
            writeln!(out, "{}{} /= {}", pad, target_ident, py_operand(value)).unwrap();
        }
        Statement::Evaluate { value, when_clauses } => {
            let value_ident = python_ident(value);
            let mut is_first = true;
            let mut other_body: Option<&Vec<Statement>> = None;
            for clause in when_clauses {
                if clause.condition == "__OTHER__" {
                    other_body = Some(&clause.body);
                    continue;
                }
                let kw = if is_first { "if" } else { "elif" };
                if let Ok(n) = clause.condition.parse::<f64>() {
                    writeln!(out, "{}{} {} == {:?}:", pad, kw, value_ident, n).unwrap();
                } else {
                    writeln!(out, "{}{} {} == {:?}:", pad, kw, value_ident, clause.condition).unwrap();
                }
                if clause.body.is_empty() {
                    writeln!(out, "{}    pass", pad).unwrap();
                } else {
                    for stmt in &clause.body {
                        translate_statement(stmt, level + 1, out);
                    }
                }
                is_first = false;
            }
            if let Some(ob) = other_body {
                if !is_first {
                    writeln!(out, "{}else:", pad).unwrap();
                } else {
                    writeln!(out, "{}if True:", pad).unwrap();
                }
                if ob.is_empty() {
                    writeln!(out, "{}    pass", pad).unwrap();
                } else {
                    for stmt in ob {
                        translate_statement(stmt, level + 1, out);
                    }
                }
            }
        }
        Statement::PerformVarying { variable, from, by, until, body } => {
            let var_ident = python_ident(variable);
            writeln!(out, "{}{} = {}", pad, var_ident, py_expr(from)).unwrap();
            let lhs = py_operand(&until.left);
            let op = py_operator(&until.operator);
            let rhs = py_operand(&until.right);
            writeln!(out, "{}while not ({} {} {}):", pad, lhs, op, rhs).unwrap();
            if body.is_empty() {
                writeln!(out, "{}    pass", pad).unwrap();
            } else {
                for stmt in body {
                    translate_statement(stmt, level + 1, out);
                }
            }
            writeln!(out, "{}{} += {}", indent(level + 1), var_ident, py_expr(by)).unwrap();
        }
        Statement::PerformUntil { condition, body, .. } => {
            let lhs = py_operand(&condition.left);
            let op = py_operator(&condition.operator);
            let rhs = py_operand(&condition.right);
            writeln!(out, "{}while not ({} {} {}):", pad, lhs, op, rhs).unwrap();
            if body.is_empty() {
                writeln!(out, "{}    pass", pad).unwrap();
            } else {
                for stmt in body {
                    translate_statement(stmt, level + 1, out);
                }
            }
        }
        Statement::String { sources, into } => {
            let into_ident = python_ident(into);
            let mut py_fmt = String::new();
            let mut py_args: Vec<String> = Vec::new();
            for src in sources {
                py_fmt.push_str("{}");
                py_args.push(py_string_source(src));
            }
            writeln!(out, "{}{} = \"{}\".format({})", pad, into_ident, py_fmt, py_args.join(", ")).unwrap();
        }
        Statement::Unstring { source, into } => {
            let src_ident = python_ident(source);
            writeln!(out, "{}_parts = {}.split(',')", pad, src_ident).unwrap();
            for (i, target) in into.iter().enumerate() {
                let target_ident = python_ident(target);
                writeln!(out, "{}{} = _parts[{}] if len(_parts) > {} else \"\"", pad, target_ident, i, i).unwrap();
            }
        }
        Statement::ComputeRounded { target, expr, scale } => {
            let target_ident = python_ident(target);
            let expr_str = py_expr(expr);
            if *scale == 0 {
                writeln!(out, "{}{} = int(({}) + (0.5 if ({}) >= 0 else -0.5))", pad, target_ident, expr_str, expr_str).unwrap();
            } else {
                let factor = 10i64.pow(*scale);
                writeln!(out, "{}{} = int(({}) * {} + (0.5 if ({}) >= 0 else -0.5)) / {}", pad, target_ident, expr_str, factor, expr_str, factor).unwrap();
            }
        }
        _ => {
            writeln!(out, "{}# unsupported statement", pad).unwrap();
        }
    }
}


fn py_operand(s: &str) -> String {
    if s.parse::<i64>().is_ok() {
        s.to_string()
    } else {
        python_ident(s)
    }
}

fn py_operator(op: &str) -> &str {
    match op {
        "=" => "==",
        "<>" => "!=",
        _ => op,
    }
}

fn py_string_source(s: &str) -> String {
    let s_trim = s.trim();
    let is_quoted = (s_trim.starts_with("'") && s_trim.ends_with("'"))
        || (s_trim.starts_with("\"") && s_trim.ends_with("\""));
    if is_quoted {
        let inner = &s_trim[1..s_trim.len() - 1];
        format!("'{}'", inner)
    } else {
        python_ident(s)
    }
}

fn py_expr(expr: &Expression) -> String {
    match expr {
        Expression::Literal(Literal::Int(n)) => format!("{}", n),
        Expression::Literal(Literal::Float(n)) => format!("{}", n),
        Expression::Literal(Literal::String(s)) => format!("{:?}", s),
        Expression::Variable(v) => python_ident(v),
        Expression::Binary { left, operator, right } => {
            format!("({} {} {})", py_expr(left), operator, py_expr(right))
        }
    }
}