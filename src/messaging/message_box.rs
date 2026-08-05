use crate::util::to_wide::to_wide_string;
use std::ffi::CString;
use windows::Win32::UI::WindowsAndMessaging::{MB_OK, MessageBoxW};
use windows::core::PCWSTR;

pub fn message_box(message: &str, title: &str) {
    let message = CString::new(message).unwrap();
    let title = CString::new(title).unwrap();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(to_wide_string(message.to_str().unwrap()).as_ptr()),
            PCWSTR(to_wide_string(title.to_str().unwrap()).as_ptr()),
            MB_OK,
        );
    }
}
