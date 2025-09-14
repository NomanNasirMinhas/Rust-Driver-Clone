#![no_std]
extern crate alloc;

#[cfg(not(test))]
extern crate wdk_panic;

use core::ptr::null_mut;

use alloc::vec::Vec;
#[cfg(not(test))]
use wdk_alloc::WdkAllocator;

#[cfg(not(test))]
#[global_allocator]
static GLOBAL_ALLOCATOR: WdkAllocator = WdkAllocator;

use wdk::{nt_success, println};
use wdk_sys::{
    ntddk::{IoCreateDevice, IoCreateSymbolicLink, IoDeleteDevice, IoDeleteSymbolicLink},
    DRIVER_OBJECT, FILE_DEVICE_SECURE_OPEN, FILE_DEVICE_UNKNOWN, NTSTATUS, PCUNICODE_STRING,
    PDEVICE_OBJECT, STATUS_SUCCESS, STATUS_UNSUCCESSFUL, UNICODE_STRING,
};

const DOS_DEVICE_NAME: &str = "\\??\\SanctumEDR";
const NT_DEVICE_NAME: &str = "\\Device\\SanctumEDR";
pub trait ToUnicodeString {
    fn to_u16_vec(&self) -> Vec<u16>;
}

impl ToUnicodeString for &str {
    fn to_u16_vec(&self) -> Vec<u16> {
        // reserve space for null terminator
        let mut buf = Vec::with_capacity(self.len() + 1);

        // iterate over each char and push the UTF-16 to the buf
        for c in self.chars() {
            let mut c_buf = [0; 2];
            let encoded = c.encode_utf16(&mut c_buf);
            buf.extend_from_slice(encoded);
        }

        buf.push(0); // add null terminator
        buf
    }
}

pub trait ToWindowsUnicodeString {
    fn to_windows_unicode_string(&self) -> Option<UNICODE_STRING>;
}

impl ToWindowsUnicodeString for Vec<u16> {
    fn to_windows_unicode_string(&self) -> Option<UNICODE_STRING> {
        create_unicode_string(self)
    }
}

// Define the create_unicode_string function
fn create_unicode_string(buffer: &Vec<u16>) -> Option<UNICODE_STRING> {
    if buffer.is_empty() {
        return None;
    }

    Some(UNICODE_STRING {
        Length: (buffer.len() as u16 - 1) * 2,
        MaximumLength: (buffer.len() as u16) * 2,
        Buffer: buffer.as_ptr() as *mut u16,
    })
}

#[export_name = "DriverEntry"] // WDF expects a symbol with the name DriverEntry
pub unsafe extern "system" fn driver_entry(
    driver: &mut DRIVER_OBJECT,
    registry_path: PCUNICODE_STRING,
) -> NTSTATUS {
    println!("Hello from Rust Diver !!!!!!");
    (*driver).DriverUnload = Some(driver_exit);
    println!(
        "You can find me loaded in memory at {:p}, with content: {:p}",
        &driver, driver
    );

    let mut dos_name = DOS_DEVICE_NAME
        .to_u16_vec()
        .to_windows_unicode_string()
        .expect("[sanctum] [-] unable to encode string to unicode.");

    let mut nt_name = NT_DEVICE_NAME
        .to_u16_vec()
        .to_windows_unicode_string()
        .expect("[sanctum] [-] unable to encode string to unicode.");

    let mut device_object: PDEVICE_OBJECT = null_mut();

    let res = IoCreateDevice(
        driver,
        0,
        &mut nt_name,
        FILE_DEVICE_UNKNOWN,
        FILE_DEVICE_SECURE_OPEN,
        0,
        &mut device_object,
    );
    if !nt_success(res) {
        println!(
            "[sanctum] [-] Unable to create device via IoCreateDevice. Failed with code: {res}."
        );
        return res;
    }

    let res = IoCreateSymbolicLink(&mut dos_name, &mut nt_name);
    if res != 0 {
        println!("[sanctum] [-] Failed to create driver symbolic link. Error: {res}");

        driver_exit(driver); // cleanup any resources before returning
        return STATUS_UNSUCCESSFUL;
    }

    STATUS_SUCCESS
}

extern "C" fn driver_exit(driver: *mut DRIVER_OBJECT) {
    // rm symbolic link
    let mut device_name = DOS_DEVICE_NAME
        .to_u16_vec()
        .to_windows_unicode_string()
        .expect("[sanctum] [-] unable to encode string to unicode.");
    let _ = unsafe { IoDeleteSymbolicLink(&mut device_name) };

    // delete the device
    unsafe {
        IoDeleteDevice((*driver).DeviceObject);
    }

    println!("[sanctum] driver unloaded successfully...");
}
