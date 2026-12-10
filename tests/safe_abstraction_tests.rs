// M13.1 - tests for safe_abstraction::generate_safe_wrapper + emit_source.

use loom::safe_abstraction::{emit_source, generate_safe_wrapper};

#[test]
fn createfilew_yields_safe_file_handle_spec() {
    let spec = generate_safe_wrapper("CreateFileW").expect("CreateFileW should wrap");
    assert_eq!(spec.wrapper_name, "SafeFileHandle");
    assert_eq!(spec.handle_type, "HANDLE");
    assert_eq!(spec.close_fn, "CloseHandle");
    assert_eq!(spec.create_fn, "CreateFileW");
    assert_eq!(spec.invalid_marker, "INVALID_HANDLE_VALUE");
    assert!(spec.safety_contract.len() >= 3, "should have at least 3 safety notes");
}

#[test]
fn readfile_does_not_wrap() {
    assert!(generate_safe_wrapper("ReadFile").is_none(), "ReadFile returns BOOL, not HANDLE");
}

#[test]
fn closehandle_does_not_wrap() {
    assert!(generate_safe_wrapper("CloseHandle").is_none(), "CloseHandle returns BOOL");
}

#[test]
fn getlasterror_does_not_wrap() {
    assert!(generate_safe_wrapper("GetLastError").is_none(), "GetLastError returns DWORD");
}

#[test]
fn unknown_api_does_not_wrap() {
    assert!(generate_safe_wrapper("NonsenseApi").is_none());
}

#[test]
fn emitted_source_contains_required_pieces() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    assert!(src.contains("pub struct SafeFileHandle"), "missing struct decl: {}", src);
    assert!(src.contains("handle: HANDLE"), "missing HANDLE field: {}", src);
    assert!(src.contains("impl SafeFileHandle"), "missing impl block: {}", src);
    assert!(src.contains("pub unsafe fn from_raw"), "missing from_raw: {}", src);
    assert!(src.contains("pub fn as_raw"), "missing as_raw: {}", src);
    assert!(src.contains("impl Drop for SafeFileHandle"), "missing Drop impl: {}", src);
    assert!(src.contains("CloseHandle(self.handle)"), "missing CloseHandle call: {}", src);
}

#[test]
fn emitted_source_isolates_unsafe() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src = emit_source(&spec);
    let unsafe_count = src.matches("unsafe").count();
    assert!(unsafe_count >= 2, "expected >= 2 unsafe keywords (from_raw, Drop): {}", unsafe_count);
    assert!(unsafe_count <= 4, "unsafe should be minimized (<= 4): {}", unsafe_count);
}

#[test]
fn emitted_source_is_deterministic() {
    let spec = generate_safe_wrapper("CreateFileW").unwrap();
    let src1 = emit_source(&spec);
    let src2 = emit_source(&spec);
    assert_eq!(src1, src2, "emit_source should be deterministic");
}
