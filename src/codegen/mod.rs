pub mod emitter;
pub use emitter::Emitter;

use crate::parser::ast::Program;
use crate::semantic::GlobalSymbols;

/// Emit valid C99 from a type-checked program.
pub fn emit(program: &Program, globals: &GlobalSymbols) -> String {
    Emitter::new(globals).emit_program(program)
}
