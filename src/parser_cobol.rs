use crate::ir::*;
use anyhow::Result;

/// Preserved-compatible entry point. Delegates to
/// `parse_program_with_unsupported` and drops the unsupported list.
pub fn parse_program(input: &str) -> Result<Vec<Statement>> {
    parse_program_with_unsupported(input).map(|p| p.statements)
}

/// Full parse entry point. Returns both Statement list and every
/// construct the parser recognized but could not fully translate.
pub fn parse_program_with_unsupported(input: &str) -> Result<ParsedProgram> {
    let mut statements = Vec::new();
    let mut main_statements: Vec<Statement> = Vec::new();
    let mut paragraphs: std::collections::HashMap<String, Vec<Statement>> = std::collections::HashMap::new();
    let mut current_para: Option<String> = None;
    let mut unsupported: Vec<UnsupportedRecord> = Vec::new();
    let mut variables: Vec<crate::ir::VariableDefinition> = Vec::new();

    let lines: Vec<&str> = input.lines().collect();
    let mut i = 0;

    while i < lines.len() {
        let raw_line = lines[i];
        let line = raw_line.replace('\u{feff}', "").trim().to_string();
        let line = line.as_str();

        if line.is_empty() { i += 1; continue; }
        if line.starts_with('*') { i += 1; continue; }

        let upper = line.to_uppercase();

        if upper.starts_with("IDENTIFICATION DIVISION")
            || upper.starts_with("ENVIRONMENT DIVISION")
            || upper.starts_with("DATA DIVISION")
            || upper.starts_with("PROCEDURE DIVISION")
            || upper.starts_with("WORKING-STORAGE SECTION")
            || upper.starts_with("FILE SECTION")
            || upper.starts_with("LINKAGE SECTION")
            || upper.starts_with("PROGRAM-ID")
            || upper.starts_with("AUTHOR")
            || upper.starts_with("DATE-WRITTEN")
        {
            i += 1;
            continue;
        }

        if let Some(var) = parse_variable_definition(line) {
            variables.push(var);
            i += 1;
            continue;
        }

        if let Some(label) = capture_paragraph_label(line) {
            if let Some(prev) = current_para.take() {
                paragraphs.insert(prev, std::mem::take(&mut statements));
            } else {
                main_statements = std::mem::take(&mut statements);
            }
            current_para = Some(label);
            i += 1;
            continue;
        }

        if upper.starts_with("EXEC SQL BEGIN DECLARE SECTION") {
            statements.push(Statement::DeclareSection { begin: true });
            while i < lines.len() {
                if lines[i].trim().to_uppercase().starts_with("END-EXEC") { break; }
                i += 1;
            }
            i += 1;
            continue;
        }

        if upper.starts_with("EXEC SQL END DECLARE SECTION") {
            statements.push(Statement::DeclareSection { begin: false });
            while i < lines.len() {
                if lines[i].trim().to_uppercase().starts_with("END-EXEC") { break; }
                i += 1;
            }
            i += 1;
            continue;
        }

        if upper.starts_with("EXEC SQL") {
            let mut sql = String::new();
            i += 1;
            while i < lines.len() {
                let sql_line = lines[i].trim();
                if sql_line.to_uppercase().starts_with("END-EXEC") { break; }
                sql.push_str(sql_line);
                sql.push(' ');
                i += 1;
            }
            statements.push(Statement::ExecSql { sql: sql.trim().to_string() });
            i += 1;
            continue;
        }

        statements.push(parse_block_statement(line, &lines, &mut i, &mut unsupported)?);
        i += 1;
    }

    if let Some(prev) = current_para.take() {
        paragraphs.insert(prev, std::mem::take(&mut statements));
    } else {
        main_statements = std::mem::take(&mut statements);
    }
    resolve_performs(&mut main_statements, &paragraphs, 0);
    truncate_moves(&mut main_statements, &variables);
    normalize_computes(&mut main_statements, &variables)?;

    Ok(ParsedProgram { statements: main_statements, unsupported, variables })
}
fn parse_variable_definition(line: &str) -> Option<VariableDefinition> {
    let clean = line.replace(".", "");
    let parts: Vec<&str> = clean.split_whitespace().collect();

    if parts.len() < 4 {
        return None;
    }

    if parts[0] == "88" {
        if parts.len() >= 4 && parts[2].eq_ignore_ascii_case("VALUE") {
            return Some(VariableDefinition {
                picture: None,
                name: parts[1].to_string(),
                pic: None,
                occurs: None,
                redefines: None,
                initial_value: Some(Literal::String(parts[3].trim_end_matches(".").to_string())),
                comp_type: None,
                ssa_version: None,
            });
        }

        return None;
    }

    if parts[0] != "01" {
        return None;
    }

    if !parts[2].eq_ignore_ascii_case("PIC") {
        return None;
    }

    let name = parts[1].to_string();

    let pic_text = parts[3].to_uppercase();

    let pic = if pic_text.contains('V') {
        Some(PicType::Decimal { scale: extract_scale(&pic_text), signed: extract_signed(&pic_text) })
    } else if pic_text.contains('9') {
        Some(PicType::Numeric { signed: extract_signed(&pic_text) })
    } else {
        Some(PicType::Alpha)
    };

    let comp_type = if clean.to_uppercase().contains("COMP-3") {
        Some(CompType::Comp3)
    } else if clean.to_uppercase().contains("COMP") {
        Some(CompType::Comp)
    } else {
        None
    };

    Some(VariableDefinition {
        picture: None,
        name,
        pic,
        occurs: None,
        redefines: None,
        initial_value: None,
        comp_type,

        ssa_version: None,
    })
}
fn parse_statement(
    line: &str,
    unsupported: &mut Vec<UnsupportedRecord>,
) -> Result<Statement> {
    let upper = line.trim().to_uppercase();

    if upper.starts_with("END-") {
        unsupported.push(UnsupportedRecord {
            kind: "end_marker".to_string(),
            text: line.to_string(),
            reason: "END-* marker reached parse_statement (defensive path)".to_string(),
        });
        return Ok(Statement::NoOp);
    }

    if line.to_uppercase().contains("PIC ") {
        unsupported.push(UnsupportedRecord {
            kind: "pic_clause".to_string(),
            text: line.to_string(),
            reason: "PIC clause reached parse_statement (defensive path)".to_string(),
        });
        return Ok(Statement::NoOp);
    }

    let clean = line.trim_end_matches('.');
    let parts: Vec<&str> = clean.split_whitespace().collect();
    if parts.is_empty() {
        anyhow::bail!("Empty statement");
    }

    match parts[0].to_lowercase().as_str() {
        "display" => {
            if parts.len() < 2 { anyhow::bail!("Invalid DISPLAY"); }
            let first = parts[1];
            if first.starts_with('\'') || first.starts_with('"') {
                let joined = parts[1..].join(" ");
                let trimmed = joined.trim_matches(|c| c == '\'' || c == '"').to_string();
                Ok(Statement::Display { value: Literal::String(trimmed), variable: None })
            } else if let Ok(n) = first.parse::<i64>() {
                Ok(Statement::Display { value: Literal::Int(n), variable: None })
            } else if let Ok(f) = first.parse::<f64>() {
                Ok(Statement::Display { value: Literal::Float(f), variable: None })
            } else {
                Ok(Statement::Display { value: Literal::String(String::new()), variable: Some(first.to_string()) })
            }
        }
        "move" => {
            if parts.len() < 4 { anyhow::bail!("Invalid MOVE"); }
            let raw = parts[1];
            let source = if raw.starts_with('\'') || raw.starts_with('"') {
                Source::LiteralString(raw.trim_matches(|c| c == '\'' || c == '"').to_string())
            } else if let Ok(n) = raw.parse::<i64>() {
                Source::Literal(n)
            } else if let Ok(f) = raw.parse::<f64>() {
                Source::LiteralFloat(f)
            } else {
                Source::Variable(raw.to_string())
            };
            let rounded = parts.len() >= 5 && parts[4].eq_ignore_ascii_case("ROUNDED");
            if rounded {
                Ok(Statement::MoveRounded { source, target: parts[3].to_string() })
            } else {
                Ok(Statement::Move { source, target: parts[3].to_string() })
            }
        }

        "add" => {
            if parts.len() < 4 { anyhow::bail!("Invalid ADD"); }
            let value = match parts[1].parse::<i64>() {
                Ok(v) => v,
                Err(_) => {
                    unsupported.push(UnsupportedRecord {
                        kind: "bad_numeric".to_string(),
                        text: parts[1].to_string(),
                        reason: "ADD operand could not be parsed as i64; defaulted to 0".to_string(),
                    });
                    0
                }
            };
            Ok(Statement::Add {
                value,
                target: parts[3].to_string(),
            })
        }
        "subtract" => {
            if parts.len() < 4 { anyhow::bail!("Invalid SUBTRACT"); }
            Ok(Statement::Subtract {
                value: parts[1].to_string(),
                target: parts[3].to_string(),
            })
        }
        "multiply" => {
            if parts.len() < 4 { anyhow::bail!("Invalid MULTIPLY"); }
            Ok(Statement::Multiply {
                value: parts[1].to_string(),
                target: parts[3].to_string(),
            })
        }
        "divide" => {
            if parts.len() < 4 { anyhow::bail!("Invalid DIVIDE"); }
            Ok(Statement::Divide {
                value: parts[1].to_string(),
                target: parts[3].to_string(),
            })
        }
        "copy" => {
            if parts.len() < 2 { anyhow::bail!("Invalid COPY"); }
            let mut replacing = Vec::new();
            if parts.len() >= 6
                && parts[2].eq_ignore_ascii_case("REPLACING")
                && parts[4].eq_ignore_ascii_case("BY")
            {
                replacing.push((
                    parts[3].replace("==", ""),
                    parts[5].trim_end_matches(".").replace("==", ""),
                ));
            }
            Ok(Statement::Copybook { name: parts[1].trim_end_matches(".").to_string(), replacing })
        }
        "replace" => {
            if parts.len() < 4 { anyhow::bail!("Invalid REPLACE"); }
            Ok(Statement::Replace { from: parts[1].replace("==", ""), to: parts[3].replace("==", "") })
        }
        "perform" => {
            if parts.len() >= 3 && parts[1].eq_ignore_ascii_case("until") {
                if parts.len() < 5 {
                    anyhow::bail!("PERFORM UNTIL needs 3-token condition (left op right): {}", line);
                }
                Ok(Statement::PerformUntil {
                    name: None,
                    condition: Condition {
                        left: parts[2].to_string(),
                        operator: parts[3].to_string(),
                        right: parts[4].to_string(),
                    },
                    body: Vec::new(),
                })
            } else if parts.len() >= 5 && parts[2..].iter().any(|p| p.eq_ignore_ascii_case("until")) {
                let until_idx = parts[2..].iter().position(|p| p.eq_ignore_ascii_case("until")).unwrap() + 2;
                if until_idx + 3 >= parts.len() {
                    anyhow::bail!("PERFORM <name> UNTIL requires 3-token condition: {}", line);
                }
                Ok(Statement::PerformUntil {
                    name: Some(parts[1].to_string()),
                    condition: Condition {
                        left: parts[until_idx+1].to_string(),
                        operator: parts[until_idx+2].to_string(),
                        right: parts[until_idx+3].to_string(),
                    },
                    body: Vec::new(),
                })
            } else if parts.len() >= 2 {
                Ok(Statement::Perform { name: Some(parts[1].to_string()), body: Vec::new() })
            } else {
                anyhow::bail!("Invalid PERFORM");
            }
        }
        "call" => {
            if parts.len() < 2 { anyhow::bail!("Invalid CALL"); }
            Ok(Statement::Call { program: parts[1].replace('"', ""), using_args: Vec::new() })
        }
        "if" => {
            if parts.len() < 4 { anyhow::bail!("Invalid IF"); }
            Ok(Statement::If {
                condition: Condition {
                    left: parts[1].to_string(),
                    operator: parts[2].to_string(),
                    right: parts[3].to_string(),
                },
                then_branch: Vec::new(),
                else_branch: None,
            })
        }
        "stop" => {
            if parts.len() >= 2 && parts[1].eq_ignore_ascii_case("run") {
                Ok(Statement::StopRun)
            } else {
                anyhow::bail!("Invalid STOP statement");
            }
        }
        "compute" => {
            if parts.len() < 4 { anyhow::bail!("Invalid COMPUTE"); }
            let is_rounded = parts[2].eq_ignore_ascii_case("ROUNDED");
            if is_rounded {
                if parts.len() < 6 || parts[3] != "=" {
                    anyhow::bail!("COMPUTE ROUNDED requires: COMPUTE <target> ROUNDED = <expr>");
                }
                Ok(Statement::ComputeRounded {
                    target: parts[1].to_string(),
                    expr: parse_expression(&parts[4..]),
                    scale: 0,
                })
            } else {
                Ok(Statement::Compute {
                    target: parts[1].to_string(),
                    expr: parse_expression(&parts[3..]),
                })
            }
        }
        "end-perform" => {
            unsupported.push(UnsupportedRecord {
                kind: "end_perform_marker".to_string(),
                text: line.to_string(),
                reason: "END-PERFORM reached parse_statement (defensive path)".to_string(),
            });
            Ok(Statement::NoOp)
        }
        "string" => {
            let tokens = tokenize_cobol(&clean);
            if tokens.len() < 4 { anyhow::bail!("Invalid STRING: {}", line); }
            let into_pos = match tokens.iter().position(|t| t.eq_ignore_ascii_case("INTO")) {
                Some(p) => p,
                None => anyhow::bail!("STRING missing INTO: {}", line),
            };
            if into_pos + 1 >= tokens.len() { anyhow::bail!("STRING missing target: {}", line); }
            let target = tokens[into_pos + 1].clone();
            let mut sources: Vec<String> = Vec::new();
            let mut i = 1;
            while i < into_pos {
                if tokens[i].eq_ignore_ascii_case("DELIMITED") {
                    if i + 2 < into_pos
                        && tokens[i+1].eq_ignore_ascii_case("BY")
                        && tokens[i+2].eq_ignore_ascii_case("SIZE")
                    {
                        i += 3;
                        continue;
                    } else {
                        anyhow::bail!("STRING: only DELIMITED BY SIZE supported: {}", line);
                    }
                }
                sources.push(tokens[i].clone());
                i += 1;
            }
            if sources.is_empty() { anyhow::bail!("STRING: no sources: {}", line); }
            Ok(Statement::String { sources, into: target })
        }
        "unstring" => {
            let tokens = tokenize_cobol(&clean);
            if tokens.len() < 7 { anyhow::bail!("Invalid UNSTRING: {}", line); }
            if !tokens[2].eq_ignore_ascii_case("DELIMITED") || !tokens[3].eq_ignore_ascii_case("BY") {
                anyhow::bail!("UNSTRING needs DELIMITED BY: {}", line);
            }
            let delim = tokens[4].trim_matches(|c| c == '\'' || c == '"');
            if delim != "," {
                anyhow::bail!("UNSTRING only supports DELIMITED BY ',' (got {:?})", delim);
            }
            if !tokens[5].eq_ignore_ascii_case("INTO") {
                anyhow::bail!("UNSTRING missing INTO: {}", line);
            }
            let source = tokens[1].clone();
            let into: Vec<String> = tokens[6..].to_vec();
            Ok(Statement::Unstring { source, into })
        }
        _ => {
            anyhow::bail!("Unknown statement: {}", line)
        }
    }
}
fn parse_block_statement(
    line: &str,
    lines: &[&str],
    i: &mut usize,
    unsupported: &mut Vec<UnsupportedRecord>,
) -> Result<Statement> {
    let upper = line.trim().to_uppercase();

    if upper.starts_with("EVALUATE ") {
        let eval_parts: Vec<&str> = line.split_whitespace().collect();
        let eval_value = eval_parts.get(1).unwrap_or(&"").to_string();
        let mut when_clauses: Vec<WhenClause> = Vec::new();
        let mut current_clause: Option<WhenClause> = None;
        *i += 1;
        while *i < lines.len() {
            let body_line = lines[*i].trim();
            let body_upper = body_line.to_uppercase();
            if body_upper == "END-EVALUATE" || body_upper == "END-EVALUATE." {
                break;
            }
            if body_upper.starts_with("WHEN ") {
                if let Some(c) = current_clause.take() {
                    when_clauses.push(c);
                }
                let when_parts: Vec<&str> = body_line.split_whitespace().collect();
                let (cond, body_start_idx) = if body_upper.starts_with("WHEN OTHER") {
                    ("__OTHER__".to_string(), 2usize)
                } else {
                    let val = when_parts.get(1).unwrap_or(&"")
                        .trim_matches(|c| c == '\'' || c == '"')
                        .to_string();
                    (val, 2usize)
                };
                let mut clause = WhenClause { condition: cond, body: Vec::new() };
                if when_parts.len() > body_start_idx {
                    let rest = when_parts[body_start_idx..].join(" ");
                    clause.body.push(parse_block_statement(&rest, lines, i, unsupported)?);
                }
                current_clause = Some(clause);
            } else if !body_line.is_empty() {
                if let Some(ref mut c) = current_clause {
                    c.body.push(parse_block_statement(body_line, lines, i, unsupported)?);
                }
            }
            *i += 1;
        }
        if let Some(c) = current_clause {
            when_clauses.push(c);
        }
        return Ok(Statement::Evaluate { value: eval_value, when_clauses });
    }

    if upper.starts_with("IF ") {
        let mut then_body = Vec::new();
        let mut else_body: Option<Vec<Statement>> = None;
        *i += 1;
        while *i < lines.len() {
            let body_line = lines[*i].trim();
            let bl_up = body_line.to_uppercase();
            if bl_up == "END-IF" || bl_up == "END-IF." {
                break;
            }
            if bl_up == "ELSE" || bl_up == "ELSE." {
                *i += 1;
                let mut eb = Vec::new();
                while *i < lines.len() {
                    let el = lines[*i].trim();
                    let el_up = el.to_uppercase();
                    if el_up == "END-IF" || el_up == "END-IF." {
                        break;
                    }
                    eb.push(parse_block_statement(el, lines, i, unsupported)?);
                    *i += 1;
                }
                else_body = Some(eb);
                break;
            }
            then_body.push(parse_block_statement(body_line, lines, i, unsupported)?);
            *i += 1;
        }
        let header_stmt = parse_statement(line, unsupported)?;
        match header_stmt {
            Statement::If { condition, .. } => {
                return Ok(Statement::If {
                    condition,
                    then_branch: then_body,
                    else_branch: else_body,
                });
            }
            _ => return Ok(header_stmt),
        }
    }

    if upper.starts_with("PERFORM VARYING ") {
        let clean_hdr = line.trim_end_matches('.');
        let hdr_parts: Vec<&str> = clean_hdr.split_whitespace().collect();
        if hdr_parts.len() < 11 {
            anyhow::bail!("Invalid PERFORM VARYING header: {}", line);
        }
        let var = hdr_parts[2].to_string();
        let from = parse_expression(&[hdr_parts[4]]);
        let by = parse_expression(&[hdr_parts[6]]);
        let until_idx = match hdr_parts.iter().position(|&p| p.eq_ignore_ascii_case("UNTIL")) {
            Some(u) => u,
            None => anyhow::bail!("PERFORM VARYING missing UNTIL clause: {}", line),
        };
        if hdr_parts.len() < until_idx + 4 {
            anyhow::bail!("PERFORM VARYING UNTIL clause incomplete: {}", line);
        }
        let until = Condition {
            left: hdr_parts[until_idx + 1].to_string(),
            operator: hdr_parts[until_idx + 2].to_string(),
            right: hdr_parts[until_idx + 3].to_string(),
        };
        let mut body = Vec::new();
        *i += 1;
        while *i < lines.len() {
            let bl = lines[*i].trim();
            let bl_up = bl.to_uppercase();
            if bl_up == "END-PERFORM" || bl_up == "END-PERFORM." {
                break;
            }
            body.push(parse_block_statement(bl, lines, i, unsupported)?);
            *i += 1;
        }
        return Ok(Statement::PerformVarying { variable: var, from, by, until, body });
    }

    if upper == "PERFORM" || upper.starts_with("PERFORM UNTIL") {
        let mut body = Vec::new();
        *i += 1;
        while *i < lines.len() {
            let bl = lines[*i].trim();
            let bl_up = bl.to_uppercase();
            if bl_up == "END-PERFORM" || bl_up == "END-PERFORM." {
                break;
            }
            body.push(parse_block_statement(bl, lines, i, unsupported)?);
            *i += 1;
        }
        let header_stmt = parse_statement(line, unsupported)?;
        match header_stmt {
            Statement::Perform { name: None, .. } => {
                return Ok(Statement::Perform { name: None, body });
            }
            Statement::PerformUntil { condition, .. } => {
                return Ok(Statement::PerformUntil { name: None, condition, body });
            }
            _ => return Ok(header_stmt),
        }
    }

    parse_statement(line, unsupported)
}

fn tokenize_cobol(input: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut in_quote: Option<char> = None;
    for c in input.chars() {
        match in_quote {
            Some(q) => {
                current.push(c);
                if c == q { in_quote = None; }
            }
            None => {
                if c == '\'' || c == '"' {
                    in_quote = Some(c);
                    current.push(c);
                } else if c.is_whitespace() {
                    if !current.is_empty() {
                        tokens.push(std::mem::take(&mut current));
                    }
                } else {
                    current.push(c);
                }
            }
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn extract_scale(pic_text: &str) -> u32 {
    let upper = pic_text.to_uppercase();
    let v_pos = match upper.find('V') {
        Some(p) => p,
        None => return 0,
    };
    let after = &upper[v_pos + 1..];
    let mut total = 0u32;
    let bytes = after.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i] as char;
        if c == '9' {
            if i + 1 < bytes.len() && bytes[i + 1] == b'(' {
                if let Some(close) = after[i + 2..].find(')') {
                    if let Ok(n) = after[i + 2..i + 2 + close].parse::<u32>() {
                        total += n;
                    }
                    i = i + 2 + close + 1;
                } else { total += 1; i += 1; }
            } else { total += 1; i += 1; }
        } else if c.is_ascii_digit() {
            total += 1;
            i += 1;
        } else {
            break;
        }
    }
    total
}

fn extract_signed(pic_text: &str) -> bool {
    pic_text.to_uppercase().contains('S')
}

fn lookup_pic_info(variables: &[VariableDefinition], name: &str) -> Option<(u32, bool)> {
    variables.iter().find(|v| v.name == name).and_then(|v| match &v.pic {
        Some(PicType::Decimal { scale, signed }) => Some((*scale, *signed)),
        Some(PicType::Numeric { signed }) => Some((0, *signed)),
        _ => None,
    })
}

fn truncate_float(f: f64, scale: u32) -> f64 {
    let factor = 10f64.powi(scale as i32);
    (f * factor).trunc() / factor
}

fn round_float(f: f64, scale: u32) -> f64 {
    let factor = 10f64.powi(scale as i32);
    let scaled = f * factor;
    let rounded = if scaled >= 0.0 {
        (scaled + 0.5).trunc()
    } else {
        (scaled - 0.5).trunc()
    };
    rounded / factor
}

fn try_normalize_move(stmt: &Statement, variables: &[VariableDefinition]) -> Option<Statement> {
    match stmt {
        Statement::Move { source, target } => {
            if let Some((scale, signed)) = lookup_pic_info(variables, target) {
                match source {
                    Source::Literal(n) => {
                        let raw = *n as f64;
                        let mut val = raw;
                        if !signed { val = val.abs(); }
                        if scale > 0 { val = truncate_float(val, scale); }
                        if (val - raw).abs() > 1e-10 {
                            return Some(Statement::Move {
                                source: Source::LiteralFloat(val),
                                target: target.clone(),
                            });
                        }
                    }
                    Source::LiteralFloat(f) => {
                        let mut val = *f;
                        if !signed { val = val.abs(); }
                        if scale > 0 { val = truncate_float(val, scale); }
                        if (val - f).abs() > 1e-10 {
                            return Some(Statement::Move {
                                source: Source::LiteralFloat(val),
                                target: target.clone(),
                            });
                        }
                    }
                    Source::Variable(_) => {
                        if scale > 0 || !signed {
                            return Some(Statement::MoveScaled {
                                source: source.clone(),
                                target: target.clone(),
                                scale,
                                rounded: false,
                                signed,
                            });
                        }
                    }
                    _ => return None,
                }
            }
            None
        }
        Statement::MoveRounded { source, target } => {
            if let Some((scale, signed)) = lookup_pic_info(variables, target) {
                match source {
                    Source::Literal(n) => {
                        let raw = *n as f64;
                        let mut val = raw;
                        if !signed { val = val.abs(); }
                        if scale > 0 { val = round_float(val, scale); }
                        return Some(Statement::Move {
                            source: Source::LiteralFloat(val),
                            target: target.clone(),
                        });
                    }
                    Source::LiteralFloat(f) => {
                        let mut val = *f;
                        if !signed { val = val.abs(); }
                        if scale > 0 { val = round_float(val, scale); }
                        return Some(Statement::Move {
                            source: Source::LiteralFloat(val),
                            target: target.clone(),
                        });
                    }
                    Source::Variable(_) => {
                        if scale > 0 || !signed {
                            return Some(Statement::MoveScaled {
                                source: source.clone(),
                                target: target.clone(),
                                scale,
                                rounded: true,
                                signed,
                            });
                        }
                    }
                    _ => return None,
                }
            }
            Some(Statement::Move {
                source: source.clone(),
                target: target.clone(),
            })
        }
        _ => None,
    }
}

fn normalize_computes(stmts: &mut [Statement], variables: &[VariableDefinition]) -> Result<()> {
    for stmt in stmts.iter_mut() {
        match stmt {
            Statement::ComputeRounded { target, scale, .. } => {
                match lookup_pic_info(variables, target) {
                    Some((s, _)) => { *scale = s; }
                    None => {
                        anyhow::bail!("COMPUTE ROUNDED requires a numeric target (variable not found or not numeric): {}", target);
                    }
                }
            }
            Statement::If { then_branch, else_branch, .. } => {
                normalize_computes(then_branch.as_mut_slice(), variables)?;
                if let Some(eb) = else_branch { normalize_computes(eb.as_mut_slice(), variables)?; }
            }
            Statement::Perform { body, .. } => normalize_computes(body.as_mut_slice(), variables)?,
            Statement::PerformUntil { body, .. } => normalize_computes(body.as_mut_slice(), variables)?,
            Statement::PerformVarying { body, .. } => normalize_computes(body.as_mut_slice(), variables)?,
            Statement::For { body, .. } => normalize_computes(body.as_mut_slice(), variables)?,
            Statement::Evaluate { when_clauses, .. } => {
                for c in when_clauses { normalize_computes(c.body.as_mut_slice(), variables)?; }
            }
            _ => {}
        }
    }
    Ok(())
}

fn truncate_moves(stmts: &mut [Statement], variables: &[VariableDefinition]) {
    for stmt in stmts.iter_mut() {
        if let Some(new_stmt) = try_normalize_move(stmt, variables) {
            *stmt = new_stmt;
        }
        match stmt {
            Statement::If { then_branch, else_branch, .. } => {
                truncate_moves(then_branch.as_mut_slice(), variables);
                if let Some(eb) = else_branch { truncate_moves(eb.as_mut_slice(), variables); }
            }
            Statement::Perform { body, .. } => truncate_moves(body.as_mut_slice(), variables),
            Statement::PerformUntil { body, .. } => truncate_moves(body.as_mut_slice(), variables),
            Statement::PerformVarying { body, .. } => truncate_moves(body.as_mut_slice(), variables),
            Statement::For { body, .. } => truncate_moves(body.as_mut_slice(), variables),
            Statement::Evaluate { when_clauses, .. } => {
                for c in when_clauses { truncate_moves(c.body.as_mut_slice(), variables); }
            }
            _ => {}
        }
    }
}

fn parse_expression(tokens: &[&str]) -> Expression {
    let expanded = expand_parens(tokens);
    let refs: Vec<&str> = expanded.iter().map(|s| s.as_str()).collect();
    let (expr, _) = parse_add_sub(&refs, 0);
    expr
}

fn expand_parens(tokens: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tokens {
        let mut s = t.to_string();
        while s.starts_with('(') {
            out.push("(".to_string());
            s = s[1..].to_string();
        }
        let mut trailing: usize = 0;
        while s.ends_with(')') {
            s = s[..s.len() - 1].to_string();
            trailing += 1;
        }
        if !s.is_empty() {
            out.push(s);
        }
        for _ in 0..trailing {
            out.push(")".to_string());
        }
    }
    out
}

fn parse_add_sub(tokens: &[&str], pos: usize) -> (Expression, usize) {
    let (mut left, mut p) = parse_mul_div(tokens, pos);
    while p < tokens.len() && (tokens[p] == "+" || tokens[p] == "-") {
        let op = tokens[p].to_string();
        let (right, np) = parse_mul_div(tokens, p + 1);
        left = Expression::Binary {
            left: Box::new(left),
            operator: op,
            right: Box::new(right),
        };
        p = np;
    }
    (left, p)
}

fn parse_mul_div(tokens: &[&str], pos: usize) -> (Expression, usize) {
    let (mut left, mut p) = parse_atom(tokens, pos);
    while p < tokens.len() && (tokens[p] == "*" || tokens[p] == "/") {
        let op = tokens[p].to_string();
        let (right, np) = parse_atom(tokens, p + 1);
        left = Expression::Binary {
            left: Box::new(left),
            operator: op,
            right: Box::new(right),
        };
        p = np;
    }
    (left, p)
}

fn parse_atom(tokens: &[&str], pos: usize) -> (Expression, usize) {
    if pos >= tokens.len() {
        return (Expression::Literal(Literal::Int(0)), pos);
    }
    if tokens[pos] == "(" {
        let (inner, np) = parse_add_sub(tokens, pos + 1);
        let np2 = if np < tokens.len() && tokens[np] == ")" { np + 1 } else { np };
        return (inner, np2);
    }
    let token = tokens[pos];
    if let Ok(num) = token.parse::<i64>() {
        return (Expression::Literal(Literal::Int(num)), pos + 1);
    }
    if let Ok(f) = token.parse::<f64>() {
        return (Expression::Literal(Literal::Float(f)), pos + 1);
    }
    (Expression::Variable(token.to_string()), pos + 1)
}


fn capture_paragraph_label(line: &str) -> Option<String> {
    let s = line.trim();
    if !s.ends_with('.') { return None; }
    let body = &s[..s.len() - 1];
    if body.is_empty() { return None; }
    let mut chars = body.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() { return None; }
    for c in chars {
        if !(c.is_ascii_alphanumeric() || c == '-') { return None; }
    }
    let upper = body.to_uppercase();
    let reserved = [
        "END-IF", "END-PERFORM", "END-EXEC",
        "STOP", "DISPLAY", "MOVE", "ADD", "COPY", "REPLACE",
        "PERFORM", "CALL", "IF", "COMPUTE",
        "EXIT", "CONTINUE", "GOBACK", "INITIALIZE", "SET",
    ];
    if reserved.contains(&upper.as_str()) { return None; }
    Some(upper)
}

fn resolve_performs(
    stmts: &mut [Statement],
    paragraphs: &std::collections::HashMap<String, Vec<Statement>>,
    depth: usize,
) {
    if depth > 16 { return; }
    for stmt in stmts.iter_mut() {
        match stmt {
            Statement::Perform { name, body } => {
                if let Some(ref n) = name {
                    if body.is_empty() {
                        if let Some(par_body) = paragraphs.get(n) {
                            let mut resolved = par_body.clone();
                            resolve_performs(resolved.as_mut_slice(), paragraphs, depth + 1);
                            *body = resolved;
                            *name = None;
                        }
                    }
                }
                resolve_performs(body.as_mut_slice(), paragraphs, depth + 1);
            }
            Statement::If { then_branch, else_branch, .. } => {
                resolve_performs(then_branch.as_mut_slice(), paragraphs, depth + 1);
                if let Some(eb) = else_branch {
                    resolve_performs(eb.as_mut_slice(), paragraphs, depth + 1);
                }
            }
            Statement::PerformUntil { name, body, .. } => {
                if let Some(ref n) = name {
                    if body.is_empty() {
                        if let Some(par_body) = paragraphs.get(n) {
                            let mut resolved = par_body.clone();
                            resolve_performs(resolved.as_mut_slice(), paragraphs, depth + 1);
                            *body = resolved;
                            *name = None;
                        }
                    }
                }
                resolve_performs(body.as_mut_slice(), paragraphs, depth + 1);
            }
            Statement::PerformVarying { body, .. } => {
                resolve_performs(body.as_mut_slice(), paragraphs, depth + 1);
            }
            Statement::For { body, .. } => {
                resolve_performs(body.as_mut_slice(), paragraphs, depth + 1);
            }
            Statement::Evaluate { when_clauses, .. } => {
                for clause in when_clauses {
                    resolve_performs(clause.body.as_mut_slice(), paragraphs, depth + 1);
                }
            }
            _ => {}
        }
    }
}