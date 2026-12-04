// src/windows_model.rs
// M9.1a - structured model of a small set of Windows user-mode APIs.
//
// Data-only module: describes API shapes and safety constraints without
// linking against the Windows SDK or providing FFI bindings.
//
// Why user-mode only: build host has Windows SDK 10.0.26100.0 but NOT
// the WDK. Kernel-mode (driver) APIs deferred to M10.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WinApiKind {
    UserMode,
    KernelMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamDirection {
    In,
    Out,
    InOut,
}

pub type StaticStr = &'static str;

#[derive(Debug, Clone, Copy)]
pub struct Param {
    pub name: StaticStr,
    pub ty: StaticStr,
    pub direction: ParamDirection,
    pub notes: StaticStr,
}

#[derive(Debug, Clone, Copy)]
pub struct WinApi {
    pub name: StaticStr,
    pub dll: StaticStr,
    pub kind: WinApiKind,
    pub return_type: StaticStr,
    pub params: &'static [Param],
    pub safety: &'static [StaticStr],
    pub resource_lifetime: Option<StaticStr>,
    pub error_handling: StaticStr,
    pub docs_url: StaticStr,
}

pub const API_MODEL_VERSION: &str = "10.0.26100.0";

pub static APIS: &[WinApi] = &[
    WinApi {
        name: "CreateFileW",
        dll: "kernel32.dll",
        kind: WinApiKind::UserMode,
        return_type: "HANDLE",
        params: &[
            Param { name: "lpFileName", ty: "LPCWSTR", direction: ParamDirection::In, notes: "Null-terminated UTF-16 path." },
            Param { name: "dwDesiredAccess", ty: "DWORD", direction: ParamDirection::In, notes: "GENERIC_READ, GENERIC_WRITE, or both." },
            Param { name: "dwShareMode", ty: "DWORD", direction: ParamDirection::In, notes: "FILE_SHARE_* flags, or 0." },
            Param { name: "lpSecurityAttributes", ty: "LPSECURITY_ATTRIBUTES", direction: ParamDirection::In, notes: "Nullable. Controls handle inheritance." },
            Param { name: "dwCreationDisposition", ty: "DWORD", direction: ParamDirection::In, notes: "CREATE_*, OPEN_*, TRUNCATE_EXISTING." },
            Param { name: "dwFlagsAndAttributes", ty: "DWORD", direction: ParamDirection::In, notes: "FILE_ATTRIBUTE_* | FILE_FLAG_*." },
            Param { name: "hTemplateFile", ty: "HANDLE", direction: ParamDirection::In, notes: "Nullable. Only for GENERIC_READ|GENERIC_WRITE." },
        ],
        safety: &[
            "Returned HANDLE must be closed via CloseHandle.",
            "INVALID_HANDLE_VALUE (-1) indicates failure; it is not NULL.",
            "lpFileName must point to valid null-terminated UTF-16.",
        ],
        resource_lifetime: Some("Owned HANDLE; caller must CloseHandle exactly once."),
        error_handling: "Returns INVALID_HANDLE_VALUE on failure. Call GetLastError.",
        docs_url: "https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-createfilew",
    },
    WinApi {
        name: "ReadFile",
        dll: "kernel32.dll",
        kind: WinApiKind::UserMode,
        return_type: "BOOL",
        params: &[
            Param { name: "hFile", ty: "HANDLE", direction: ParamDirection::In, notes: "Handle with GENERIC_READ." },
            Param { name: "lpBuffer", ty: "LPVOID", direction: ParamDirection::Out, notes: "Buffer for bytes." },
            Param { name: "nNumberOfBytesToRead", ty: "DWORD", direction: ParamDirection::In, notes: "Buffer capacity." },
            Param { name: "lpNumberOfBytesRead", ty: "LPDWORD", direction: ParamDirection::Out, notes: "Receives actual bytes read." },
            Param { name: "lpOverlapped", ty: "LPOVERLAPPED", direction: ParamDirection::InOut, notes: "Nullable unless FILE_FLAG_OVERLAPPED." },
        ],
        safety: &[
            "lpBuffer must be valid for nNumberOfBytesToRead bytes.",
            "lpNumberOfBytesRead must not be NULL unless FILE_FLAG_OVERLAPPED.",
            "Handle must remain valid for the duration of the call.",
        ],
        resource_lifetime: None,
        error_handling: "Returns 0 on failure. Call GetLastError. Returns 0 + ERROR_HANDLE_EOF at EOF.",
        docs_url: "https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-readfile",
    },
    WinApi {
        name: "CloseHandle",
        dll: "kernel32.dll",
        kind: WinApiKind::UserMode,
        return_type: "BOOL",
        params: &[
            Param { name: "hObject", ty: "HANDLE", direction: ParamDirection::In, notes: "Handle to close. Consumed." },
        ],
        safety: &[
            "Must not be called twice on the same handle.",
            "Caller must not use the handle after this call.",
        ],
        resource_lifetime: Some("Consumes the HANDLE."),
        error_handling: "Returns 0 on failure (invalid or already-closed).",
        docs_url: "https://learn.microsoft.com/en-us/windows/win32/api/handleapi/nf-handleapi-closehandle",
    },
    WinApi {
        name: "GetLastError",
        dll: "kernel32.dll",
        kind: WinApiKind::UserMode,
        return_type: "DWORD",
        params: &[],
        safety: &[
            "Thread-local. Only meaningful immediately after a failed API call on the same thread.",
        ],
        resource_lifetime: None,
        error_handling: "Does not fail. Returns last error on calling thread.",
        docs_url: "https://learn.microsoft.com/en-us/windows/win32/api/errhandlingapi/nf-errhandlingapi-getlasterror",
    },
];

pub fn find(name: &str) -> Option<&'static WinApi> {
    APIS.iter().find(|api| api.name == name)
}

pub fn by_kind(kind: WinApiKind) -> Vec<&'static WinApi> {
    APIS.iter().filter(|api| api.kind == kind).collect()
}

pub fn validate() -> Result<(), Vec<String>> {
    let mut errors: Vec<String> = Vec::new();
    for api in APIS {
        if api.name.is_empty() { errors.push("API with empty name".to_string()); }
        if api.dll.is_empty() { errors.push(format!("{}: empty dll", api.name)); }
        if api.return_type.is_empty() { errors.push(format!("{}: empty return_type", api.name)); }
        if api.docs_url.is_empty() { errors.push(format!("{}: empty docs_url", api.name)); }
        if api.safety.is_empty() { errors.push(format!("{}: no safety notes", api.name)); }
        if api.error_handling.is_empty() { errors.push(format!("{}: no error_handling", api.name)); }
        for p in api.params {
            if p.name.is_empty() { errors.push(format!("{}: param empty name", api.name)); }
            if p.ty.is_empty() { errors.push(format!("{}: param {} empty ty", api.name, p.name)); }
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors) }
}
