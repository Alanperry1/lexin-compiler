pub mod ast;
pub mod parser;
pub use ast::Program;
pub use parser::Parser;

/// Convenience: parse a token stream into a Program.
pub fn parse(
    tokens: Vec<crate::lexer::SpannedToken>,
    file: &str,
) -> (Program, crate::error::DiagnosticBag) {
    let mut p = Parser::new(tokens, file);
    let prog = p.parse_program();
    (prog, p.diagnostics)
}
