use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MessageBoxW};
//  cstreing

use std::ffi::CString;
use windows::core::PCWSTR;

fn to_wide_string(s: &str) -> Vec<u16> {
    let mut wide: Vec<u16> = s.encode_utf16().collect();
    wide.push(0);
    wide
}

fn main() {
    let message = CString::new("Hello, World!").unwrap();
    let title = CString::new("Greetings").unwrap();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(to_wide_string(message.to_str().unwrap()).as_ptr()),
            PCWSTR(to_wide_string(title.to_str().unwrap()).as_ptr()),
            MB_OK,
        );
    }
}
