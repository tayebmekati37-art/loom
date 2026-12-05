// M9.1b - tests for the Windows user-mode API model.
//
// Verifies: presence of the 4 modeled APIs, structural shape
// (param counts), invariants (validate() Ok), SDK version pin,
// and the deliberate absence of kernel-mode entries (WDK absent
// on the M9 build host).

use loom::windows_model::{by_kind, find, validate, APIS, API_MODEL_VERSION, WinApiKind};

#[test]
fn find_createfilew_returns_some() {
    let api = find("CreateFileW").expect("CreateFileW should be modeled");
    assert_eq!(api.dll, "kernel32.dll");
    assert_eq!(api.kind, WinApiKind::UserMode);
}

#[test]
fn find_unknown_returns_none() {
    assert!(find("NonsenseApi").is_none());
}

#[test]
fn by_kind_user_mode_returns_four() {
    assert_eq!(by_kind(WinApiKind::UserMode).len(), 4);
}

#[test]
fn by_kind_kernel_mode_returns_zero() {
    assert_eq!(by_kind(WinApiKind::KernelMode).len(), 0, "No kernel-mode APIs should be modeled (no WDK on build host)");
}

#[test]
fn validate_passes() {
    let r = validate();
    assert!(r.is_ok(), "model validation failed: {:?}", r);
}

#[test]
fn createfilew_has_seven_params() {
    let api = find("CreateFileW").unwrap();
    assert_eq!(api.params.len(), 7);
}

#[test]
fn readfile_has_five_params() {
    let api = find("ReadFile").unwrap();
    assert_eq!(api.params.len(), 5);
}

#[test]
fn closehandle_has_one_param() {
    let api = find("CloseHandle").unwrap();
    assert_eq!(api.params.len(), 1);
}

#[test]
fn getlasterror_has_zero_params() {
    let api = find("GetLastError").unwrap();
    assert_eq!(api.params.len(), 0);
}

#[test]
fn every_api_has_safety_notes_and_error_handling() {
    for api in APIS {
        assert!(!api.safety.is_empty(), "{}: no safety notes", api.name);
        assert!(!api.error_handling.is_empty(), "{}: no error_handling", api.name);
        assert!(!api.docs_url.is_empty(), "{}: no docs_url", api.name);
        assert!(!api.return_type.is_empty(), "{}: no return_type", api.name);
    }
}

#[test]
fn every_param_has_name_and_type() {
    for api in APIS {
        for p in api.params {
            assert!(!p.name.is_empty(), "{}: empty param name", api.name);
            assert!(!p.ty.is_empty(), "{}: param {} empty ty", api.name, p.name);
        }
    }
}

#[test]
fn api_model_version_matches_sdk() {
    assert_eq!(API_MODEL_VERSION, "10.0.26100.0");
}

#[test]
fn createfilew_has_resource_lifetime() {
    let api = find("CreateFileW").unwrap();
    assert!(api.resource_lifetime.is_some(), "CreateFileW returns an owned HANDLE");
}

#[test]
fn closehandle_has_resource_lifetime() {
    let api = find("CloseHandle").unwrap();
    assert!(api.resource_lifetime.is_some(), "CloseHandle consumes a HANDLE");
}

#[test]
fn readfile_and_getlasterror_have_no_resource_lifetime() {
    assert!(find("ReadFile").unwrap().resource_lifetime.is_none());
    assert!(find("GetLastError").unwrap().resource_lifetime.is_none());
}
