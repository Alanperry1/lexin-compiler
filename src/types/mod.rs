pub mod ty;
pub use ty::Ty;

use crate::parser::ast::TypeExpr;
use std::collections::HashMap;

/// Resolve a syntactic TypeExpr into a semantic Ty, given a map of generic param names.
pub fn resolve_type(te: &TypeExpr, generics: &HashMap<String, ()>) -> Ty {
    match te {
        TypeExpr::Void(_) => Ty::Void,
        TypeExpr::Named(name, _) => match name.as_str() {
            "int"    => Ty::Int,
            "float"  => Ty::Float,
            "bool"   => Ty::Bool,
            "char"   => Ty::Char,
            "string" => Ty::Str,
            "void"   => Ty::Void,
            n if generics.contains_key(n) => Ty::Generic(n.to_string()),
            n        => Ty::Named(n.to_string(), Vec::new()),
        },
        TypeExpr::Generic(name, args, _) => {
            let resolved_args: Vec<Ty> = args.iter().map(|a| resolve_type(a, generics)).collect();
            Ty::Named(name.clone(), resolved_args)
        }
        TypeExpr::Ptr(inner, _) => Ty::Ptr(Box::new(resolve_type(inner, generics))),
        TypeExpr::Fn(params, ret, _) => {
            let param_tys: Vec<Ty> = params.iter().map(|p| resolve_type(p, generics)).collect();
            let ret_ty = resolve_type(ret, generics);
            Ty::Fn(param_tys, Box::new(ret_ty))
        }
    }
}
