#![no_std]
#![allow(non_snake_case)]

use wdk::sys::*;

#[link_section = "INIT"]
#[no_mangle]
pub extern "system" fn DriverEntry(
    driver: PDRIVER_OBJECT,
    registry_path: PUNICODE_STRING,
) -> NTSTATUS {
    unsafe {
        let _ = driver;
        let _ = registry_path;
    }
    STATUS_SUCCESS
}

