//! # just-damn
//!
//! Zero dependencies. One word. Native popup support.

use std::io;
use std::process::Command;

/// Returns "damn".
///
/// ```
/// assert_eq!(just_damn::damn(), "damn");
/// ```
pub const fn damn() -> &'static str {
    "damn"
}

/// Returns "DAMN".
pub const fn loud_damn() -> &'static str {
    "DAMN"
}

/// Prints "damn" to standard output.
pub fn say_damn() {
    println!("damn");
}

/// Launches a native DAMN dialog or notification.
///
/// Requires PowerShell on Windows, osascript on macOS, or zenity/xmessage/notify-send
/// on Linux. Returns an error when no supported launcher can be started.
/// Linux notifications are not modal dialogs.
pub fn try_throw_damn_ui() -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        Command::new("powershell")
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-Command",
                "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show('DAMN', 'damn')",
            ])
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "macos")]
    {
        Command::new("osascript")
            .args([
                "-e",
                r#"display dialog "DAMN" with title "damn" buttons {"damn"} default button 1"#,
            ])
            .spawn()
            .map(|_| ())
    }
    #[cfg(target_os = "linux")]
    {
        let options: &[(&str, &[&str])] = &[
            ("zenity", &["--info", "--title=damn", "--text=DAMN"]),
            ("xmessage", &["-center", "DAMN"]),
            ("notify-send", &["damn", "DAMN"]),
        ];
        let mut last_error = None;
        for (program, args) in options {
            match Command::new(program).args(*args).spawn() {
                Ok(_) => return Ok(()),
                Err(e) => last_error = Some(e),
            }
        }
        Err(last_error.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "no UI launcher available")
        }))
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "unsupported platform",
        ))
    }
}

/// Best-effort native DAMN popup. For error handling, use `try_throw_damn_ui`.
pub fn throw_damn_ui() {
    let _ = try_throw_damn_ui();
}

/// Always evaluates to "damn".
///
/// ```
/// assert_eq!(just_damn::damn!(), "damn");
/// assert_eq!(just_damn::damn!(literally anything), "damn");
/// ```
#[macro_export]
macro_rules! damn {
    ($($anything:tt)*) => {
        "damn"
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_says_damn() {
        say_damn();
        println!("damn()      => {}", damn());
        println!("loud_damn() => {}", loud_damn());
        println!("damn!()     => {}", damn!(anything));
        assert_eq!(damn(), "damn");
        assert_eq!(loud_damn(), "DAMN");
        assert_eq!(damn!(), "damn");
        assert_eq!(damn!(literally anything), "damn");
    }
}
