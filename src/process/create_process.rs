use crate::util::to_wide::to_wide_string;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{
    CreateProcessW, PROCESS_CREATION_FLAGS, PROCESS_INFORMATION, STARTUPINFOW,
};

pub fn create_process(executable_path: &str) -> Result<u32, String> {
    let mut cmd = to_wide_string(executable_path);
    let mut startup_info = STARTUPINFOW::default();
    let mut process_info = PROCESS_INFORMATION::default();

    let cmd_pwstr = windows::core::PWSTR(cmd.as_mut_ptr());

    let result = unsafe {
        CreateProcessW(
            None,
            Some(cmd_pwstr),
            None,
            None,
            false,
            PROCESS_CREATION_FLAGS(0),
            None,
            None,
            &mut startup_info,
            &mut process_info,
        )
    };

    match result {
        Ok(()) => {
            let pid = process_info.dwProcessId;
            unsafe {
                let _ = CloseHandle(process_info.hProcess);
                let _ = CloseHandle(process_info.hThread);
            }
            Ok(pid)
        }
        Err(e) => Err(format!("Failed to create process: {}", e)),
    }
}
