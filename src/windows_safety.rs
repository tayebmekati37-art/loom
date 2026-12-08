// src/windows_safety.rs
// M12.1 - Windows API safety analyzer.
//
// Walks a Loom Program's IR and reports structural issues in the use of
// Windows API calls. Uses crate::windows_model for API metadata (M9.1a).
//
// Design: Windows API calls use the existing Statement::Call variant.
//   program     = API name (e.g. "CreateFileW")
//   using_args  = argument names/expressions
// No new IR variant is required. This keeps the analyzer compatible with
// every existing translator (which already handle Statement::Call).
//
// M12.1 checks:
//   1. Unknown Windows API  (name looks like a Windows API, not in model) -> Warning
//   2. Wrong arg count      (model expects N params, call has M)          -> Warning
//   3. Handle leak (rough)  (CreateFileW without CloseHandle before STOP) -> Error
//
// NOT checked (documented in docs/M12_WINDOWS_SAFETY.md):
//   - Argument direction (In/Out/InOut) - parser provides names only
//   - Handle aliasing after close       - needs full dataflow
//   - GetLastError usage                - flow-sensitive
//   - Thread safety, kernel-mode APIs

use crate::ir::{Program, Statement};
use crate::windows_model;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity { Error, Warning, Info }

#[derive(Debug, Clone)]
pub struct Finding {
    pub severity: Severity,
    pub api: Option<String>,
    pub message: String,
}

pub fn analyze(program: &Program) -> Vec<Finding> {
    let mut findings: Vec<Finding> = Vec::new();
    check_calls(&program.statements, &mut findings);
    check_handle_lifetime(&program.statements, &mut findings);
    findings
}

fn check_calls(stmts: &[Statement], out: &mut Vec<Finding>) {
    for stmt in stmts {
        match stmt {
            Statement::Call { program, using_args } => {
                if let Some(api) = windows_model::find(program) {
                    if using_args.len() != api.params.len() {
                        out.push(Finding {
                            severity: Severity::Warning,
                            api: Some(program.clone()),
                            message: format!("{}: model expects {} param(s), call provides {}",
                                program, api.params.len(), using_args.len()),
                        });
                    }
                } else if looks_like_windows_api(program) {
                    out.push(Finding {
                        severity: Severity::Warning,
                        api: Some(program.clone()),
                        message: format!("Unknown Windows API '{}': not in windows_model. Cannot verify safety.", program),
                    });
                }
            }
            Statement::If { then_branch, else_branch, .. } => {
                check_calls(then_branch, out);
                if let Some(eb) = else_branch { check_calls(eb, out); }
            }
            Statement::For { body, .. }
            | Statement::Perform { body, .. }
            | Statement::PerformUntil { body, .. }
            | Statement::PerformVarying { body, .. } => {
                check_calls(body, out);
            }
            _ => {}
        }
    }
}

fn looks_like_windows_api(name: &str) -> bool {
    let stems = ["Create", "Open", "Read", "Write", "Close", "Get", "Set", "DeviceIo", "DriverEntry"];
    stems.iter().any(|s| name.starts_with(s))
}

fn check_handle_lifetime(stmts: &[Statement], out: &mut Vec<Finding>) {
    let mut saw_create = false;
    let mut saw_close = false;
    for stmt in stmts {
        if let Statement::Call { program, .. } = stmt {
            if program == "CreateFileW" { saw_create = true; }
            if program == "CloseHandle" { saw_close = true; }
        }
        if matches!(stmt, Statement::StopRun) { break; }
    }
    if saw_create && !saw_close {
        out.push(Finding {
            severity: Severity::Error,
            api: Some("CreateFileW".to_string()),
            message: "CreateFileW called but no CloseHandle before STOP RUN - potential handle leak".to_string(),
        });
    }
}
