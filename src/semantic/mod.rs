pub mod scope;
pub mod type_checker;
pub use scope::{ClassInfo, FnInfo, GlobalSymbols, MethodInfo, ScopeStack, StructInfo};
pub use type_checker::{Resolver, TypeChecker};

use crate::error::DiagnosticBag;
use crate::parser::ast::Program;

/// Run the full semantic analysis pipeline on a parsed program.
/// Returns the GlobalSymbols for use by the code generator.
pub fn analyze(
    program: &Program,
    file: &str,
    diagnostics: &mut DiagnosticBag,
) -> GlobalSymbols {
    let mut resolver = Resolver::new(file, diagnostics);
    resolver.resolve_program(program);
    let globals = resolver.globals;
    {
        let mut checker = TypeChecker::new(&globals, file, diagnostics);
        checker.check_program(program);
    }
    globals
}
