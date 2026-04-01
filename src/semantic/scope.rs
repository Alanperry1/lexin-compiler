use std::collections::HashMap;
use crate::types::Ty;

/// A symbol in the symbol table.
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub ty: Ty,
}

/// A scope stack. Each frame is a map of name → Symbol.
#[derive(Debug, Default)]
pub struct ScopeStack {
    frames: Vec<HashMap<String, Symbol>>,
}

impl ScopeStack {
    pub fn new() -> Self {
        ScopeStack::default()
    }

    pub fn push(&mut self) {
        self.frames.push(HashMap::new());
    }

    pub fn pop(&mut self) {
        self.frames.pop();
    }

    pub fn define(&mut self, name: String, ty: Ty) {
        if let Some(frame) = self.frames.last_mut() {
            frame.insert(name.clone(), Symbol { name, ty });
        }
    }

    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        for frame in self.frames.iter().rev() {
            if let Some(sym) = frame.get(name) {
                return Some(sym);
            }
        }
        None
    }
}

/// Per-class metadata stored during semantic analysis.
#[derive(Debug, Clone)]
pub struct ClassInfo {
    pub name: String,
    pub base: Option<String>,
    pub fields: Vec<(String, Ty)>,
    pub methods: Vec<MethodInfo>,
    pub generics: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct MethodInfo {
    pub name: String,
    pub is_virtual: bool,
    pub params: Vec<Ty>,
    pub ret: Ty,
}

/// Per-struct metadata.
#[derive(Debug, Clone)]
pub struct StructInfo {
    pub name: String,
    pub fields: Vec<(String, Ty)>,
    pub generics: Vec<String>,
}

/// Per-function metadata.
#[derive(Debug, Clone)]
pub struct FnInfo {
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<Ty>,
    pub ret: Ty,
}

/// Global symbol tables built during the resolution pass.
#[derive(Debug, Default)]
pub struct GlobalSymbols {
    pub functions: HashMap<String, FnInfo>,
    pub structs: HashMap<String, StructInfo>,
    pub classes: HashMap<String, ClassInfo>,
}
