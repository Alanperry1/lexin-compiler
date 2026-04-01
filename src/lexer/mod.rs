pub mod token;
pub mod lexer;
pub use token::{SpannedToken, Token};
pub use lexer::Lexer;

/// Convenience: tokenize a string slice.
pub fn tokenize(source: &str, file: &str) -> (Vec<SpannedToken>, crate::error::DiagnosticBag) {
    let chars: Vec<char> = source.chars().collect();
    Lexer::new(&chars, file).tokenize()
}
