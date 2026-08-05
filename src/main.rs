mod messaging;
mod process;
mod util;

use messaging::message_box::message_box;
use process::create_process::create_process;
fn main() {
    message_box("Hello, World!", "Greetings");
    print!("launching notepad...");
    match create_process("C:\\Windows\\System32\\notepad.exe") {
        Ok(_) => println!("Notepad launched successfully."),
        Err(e) => eprintln!("Failed to launch Notepad: {}", e),
    }
}
