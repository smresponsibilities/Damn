mod overlay;
pub use overlay::OverlayConfig;

/// Launch the default ten-second full-screen overlay.
pub fn smash_screen() -> io::Result<()> {
    overlay::run_overlay(&OverlayConfig::default())
}

/// Launch the full-screen overlay with custom settings.
pub fn smash_screen_with(config: &OverlayConfig) -> io::Result<()> {
    overlay::run_overlay(config)
}

//! # just-damn
//!
//! Zero dependencies. Text and native UI output.

use std::io;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static COUNTER: AtomicU64 = AtomicU64::new(0x9e37_79b9_7f4a_7c15);

/// Selects stdout or native visual output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamnMode {
    Text,
    Visual,
}

/// Selects the style of DAMN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DamnVariant {
    Classic,
    LongN,
    StretchLetters,
    Random,
}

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

/// Prints "damn" to stdout.
pub fn say_damn() {
    println!("{}", damn());
}

/// Returns "damn" with 2–12 n characters.
pub fn damn_long_n() -> String {
    format!("dam{}", "n".repeat(rand_range(2, 12)))
}

/// Repeats every letter a random number of times.
pub fn damn_multi_letters() -> String {
    let mut d = rand_range(1, 4);
    let mut a = rand_range(1, 7);
    let mut m = rand_range(1, 5);
    let mut n = rand_range(1, 10);
    if d == 1 && a == 1 && m == 1 && n == 1 {
        match rand_range(0, 3) {
            0 => d = 3,
            1 => a = 4,
            2 => m = 3,
            _ => n = 5,
        }
    }
    format!(
        "{}{}{}{}",
        "d".repeat(d),
        "a".repeat(a),
        "m".repeat(m),
        "n".repeat(n)
    )
}

/// Builds a variant with optional uppercase output.
pub fn damn_variant(variant: DamnVariant, loud: bool) -> String {
    let result = match variant {
        DamnVariant::Classic => damn().to_owned(),
        DamnVariant::LongN => damn_long_n(),
        DamnVariant::StretchLetters => damn_multi_letters(),
        DamnVariant::Random => match rand_range(0, 2) {
            0 => damn().to_owned(),
            1 => damn_long_n(),
            _ => damn_multi_letters(),
        },
    };
    if loud {
        result.to_uppercase()
    } else {
        result
    }
}

/// Prints or displays the generated message and returns it.
pub fn trigger_damn(mode: DamnMode, variant: DamnVariant, loud: bool) -> io::Result<String> {
    let message = damn_variant(variant, loud);
    match mode {
        DamnMode::Text => println!("{message}"),
        DamnMode::Visual => throw_damn_ui_message(&message)?,
    }
    Ok(message)
}

/// Best-effort native popup for backwards compatibility.
pub fn throw_damn_ui() {
    let _ = throw_damn_ui_message(loud_damn());
}

/// Launches a native dialog or notification and checks its exit status.
pub fn throw_damn_ui_message(message: &str) -> io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        let escaped = message.replace('\'', "''");
        let script = format!(
            "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show('{escaped}', 'DAMN') | Out-Null"
        );
        let status = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!("powershell exited with {status}")))
        }
    }
    #[cfg(target_os = "macos")]
    {
        let status = Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                r#"display dialog (item 1 of argv) with title "DAMN" buttons {"DAMN"} default button "DAMN""#,
                "-e",
                "end run",
                "--",
                message,
            ])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!("osascript exited with {status}")))
        }
    }
    #[cfg(target_os = "linux")]
    {
        let zenity = Command::new("zenity")
            .args(["--info", "--title=DAMN", &format!("--text={message}")])
            .status();
        if zenity.is_ok_and(|status| status.success()) {
            return Ok(());
        }
        let status = Command::new("notify-send")
            .args(["DAMN", message])
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other(format!(
                "notify-send exited with {status}"
            )))
        }
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = message;
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Visual UI popup is not supported on this platform",
        ))
    }
}

/// Error-aware popup launcher preserved from earlier releases.
pub fn try_throw_damn_ui() -> io::Result<()> {
    throw_damn_ui_message(loud_damn())
}

/// Expands to "damn" and ignores any supplied tokens.
#[macro_export]
macro_rules! damn {
    ($($anything:tt)*) => {
        $crate::damn()
    };
}

fn next_u64() -> u64 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_nanos() as u64);
    let count = COUNTER.fetch_add(0x9e37_79b9_7f4a_7c15, Ordering::Relaxed);
    let mut x = nanos ^ count.rotate_left(17) ^ 0xbf58_476d_1ce4_e5b9;
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn rand_range(min: usize, max: usize) -> usize {
    debug_assert!(min <= max);
    min + (next_u64() % (max - min + 1) as u64) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outputs_and_variants() {
        say_damn();
        println!("damn() => {}", damn());
        println!("loud_damn() => {}", loud_damn());
        println!("damn!() => {}", damn!(anything));
        let long = damn_long_n();
        let multi = damn_multi_letters();
        println!("long => {long}");
        println!("multi => {multi}");
        let output = trigger_damn(DamnMode::Text, DamnVariant::Random, true).unwrap();
        println!("trigger => {output}");
        assert_eq!(damn(), "damn");
        assert_eq!(loud_damn(), "DAMN");
        assert_eq!(damn!(), "damn");
        assert_eq!(damn!(anything), "damn");
        assert!(long.starts_with("dam"));
        assert!((5..=15).contains(&long.len()));
        assert!(long[3..].bytes().all(|byte| byte == b'n'));
        let mut stage = 0;
        for letter in multi.bytes() {
            let index = match letter {
                b'd' => 0,
                b'a' => 1,
                b'm' => 2,
                b'n' => 3,
                _ => panic!("unexpected character"),
            };
            assert!(index >= stage);
            stage = index;
        }
        assert_eq!(stage, 3);
        assert!(output.bytes().all(|byte| byte.is_ascii_uppercase()));
    }
}
