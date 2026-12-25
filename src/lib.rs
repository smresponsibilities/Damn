//! # damn
//!
//! Zero dependencies. One word. Damn.

/// Returns "damn".
///
/// ```
/// assert_eq!(damn::damn(), "damn");
/// ```
pub const fn damn() -> &'static str {
    "damn"
}

/// Prints "damn" to standard output.
pub fn say_damn() {
    println!("damn");
}

/// Returns "DAMN".
pub const fn loud_damn() -> &'static str {
    "DAMN"
}

/// Expands to "damn", regardless of the supplied tokens.
///
/// ```
/// assert_eq!(damn::damn!(), "damn");
/// assert_eq!(damn::damn!(my code broke), "damn");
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
    fn returns_damn() {
        assert_eq!(damn(), "damn");
        assert_eq!(loud_damn(), "DAMN");
        assert_eq!(damn!(), "damn");
        assert_eq!(damn!(anything 123), "damn");
    }
}
