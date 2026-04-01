use std::collections::HashMap;

use crate::error::{Diagnostic, DiagnosticBag, Span};
use crate::parser::ast::*;
use crate::types::{resolve_type, Ty};
use super::scope::{ClassInfo, FnInfo, GlobalSymbols, MethodInfo, ScopeStack, StructInfo};

/// First pass: register all top-level declarations into GlobalSymbols.
pub struct Resolver<'a> {
    pub globals: GlobalSymbols,
    pub diagnostics: &'a mut DiagnosticBag,
    pub file: String,
}

impl<'a> Resolver<'a> {
    pub fn new(file: &str, diagnostics: &'a mut DiagnosticBag) -> Self {
        Resolver { globals: GlobalSymbols::default(), diagnostics, file: file.to_string() }
    }

    fn span(&self, loc: &Loc) -> Span {
        Span::new(self.file.clone(), loc.line, loc.col)
    }

    fn generics_map(generics: &[String]) -> HashMap<String, ()> {
        generics.iter().map(|g| (g.clone(), ())).collect()
    }

    pub fn resolve_program(&mut self, program: &Program) {
        for item in &program.items {
            self.resolve_item(item);
        }
    }

    fn resolve_item(&mut self, item: &Item) {
        match item {
            Item::FnDecl { name, generics, params, ret, loc, .. } => {
                let gmap = Self::generics_map(generics);
                let param_tys = params.iter().map(|p| resolve_type(&p.ty, &gmap)).collect();
                let ret_ty = resolve_type(ret, &gmap);
                if self.globals.functions.contains_key(name) {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("function '{}' already defined", name),
                    ));
                }
                self.globals.functions.insert(name.clone(), FnInfo {
                    name: name.clone(),
                    generics: generics.clone(),
                    params: param_tys,
                    ret: ret_ty,
                });
            }
            Item::StructDecl { name, generics, fields, loc } => {
                let gmap = Self::generics_map(generics);
                let field_tys = fields.iter().map(|f| (f.name.clone(), resolve_type(&f.ty, &gmap))).collect();
                if self.globals.structs.contains_key(name) {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("struct '{}' already defined", name),
                    ));
                }
                self.globals.structs.insert(name.clone(), StructInfo {
                    name: name.clone(),
                    fields: field_tys,
                    generics: generics.clone(),
                });
            }
            Item::ClassDecl { name, generics, base, fields, methods, loc } => {
                let gmap = Self::generics_map(generics);
                let field_tys = fields.iter().map(|f| (f.name.clone(), resolve_type(&f.ty, &gmap))).collect();
                let method_infos = methods.iter().map(|m| {
                    let mgmap = {
                        let mut g = gmap.clone();
                        for gp in &m.generics { g.insert(gp.clone(), ()); }
                        g
                    };
                    let param_tys: Vec<Ty> = m.params.iter().filter_map(|p| match p {
                        MethodParam::SelfParam(_) => None,
                        MethodParam::Typed(p) => Some(resolve_type(&p.ty, &mgmap)),
                    }).collect();
                    let ret_ty = resolve_type(&m.ret, &mgmap);
                    MethodInfo {
                        name: m.name.clone(),
                        is_virtual: m.is_virtual,
                        params: param_tys,
                        ret: ret_ty,
                    }
                }).collect();
                if self.globals.classes.contains_key(name) {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("class '{}' already defined", name),
                    ));
                }
                self.globals.classes.insert(name.clone(), ClassInfo {
                    name: name.clone(),
                    base: base.clone(),
                    fields: field_tys,
                    methods: method_infos,
                    generics: generics.clone(),
                });
            }
        }
    }
}

/// Second pass: type-check bodies.
pub struct TypeChecker<'a> {
    pub globals: &'a GlobalSymbols,
    pub diagnostics: &'a mut DiagnosticBag,
    pub file: String,
    scopes: ScopeStack,
    current_return_ty: Ty,
    current_self_ty: Option<Ty>,
    current_generics: HashMap<String, ()>,
}

impl<'a> TypeChecker<'a> {
    pub fn new(globals: &'a GlobalSymbols, file: &str, diagnostics: &'a mut DiagnosticBag) -> Self {
        TypeChecker {
            globals,
            diagnostics,
            file: file.to_string(),
            scopes: ScopeStack::new(),
            current_return_ty: Ty::Void,
            current_self_ty: None,
            current_generics: HashMap::new(),
        }
    }

    fn span(&self, loc: &Loc) -> Span {
        Span::new(self.file.clone(), loc.line, loc.col)
    }

    fn error(&mut self, loc: &Loc, msg: impl Into<String>) -> Ty {
        self.diagnostics.push(Diagnostic::error(self.span(loc), msg));
        Ty::Error
    }

    pub fn check_program(&mut self, program: &Program) {
        self.scopes.push(); // global scope
        // Pre-populate global scope with function names
        for (name, info) in &self.globals.functions {
            self.scopes.define(name.clone(), Ty::Fn(info.params.clone(), Box::new(info.ret.clone())));
        }
        for item in &program.items {
            self.check_item(item);
        }
        self.scopes.pop();
    }

    fn check_item(&mut self, item: &Item) {
        match item {
            Item::FnDecl { name, generics, params, ret, body, loc } => {
                self.current_generics = generics.iter().map(|g| (g.clone(), ())).collect();
                self.current_return_ty = resolve_type(ret, &self.current_generics);
                self.scopes.push();
                for param in params {
                    let pty = resolve_type(&param.ty, &self.current_generics);
                    self.scopes.define(param.name.clone(), pty);
                }
                self.check_stmt(body);
                self.scopes.pop();
                self.current_generics.clear();
                let _ = (name, loc);
            }
            Item::StructDecl { .. } => { /* fields validated at resolve time */ }
            Item::ClassDecl { name, generics, fields, methods, loc, .. } => {
                let gmap: HashMap<String, ()> = generics.iter().map(|g| (g.clone(), ())).collect();
                self.current_self_ty = Some(Ty::Named(name.clone(), generics.iter().map(|g| Ty::Generic(g.clone())).collect()));
                for method in methods {
                    if let Some(body) = &method.body {
                        let mut mg = gmap.clone();
                        for gp in &method.generics { mg.insert(gp.clone(), ()); }
                        self.current_generics = mg;
                        self.current_return_ty = resolve_type(&method.ret, &self.current_generics);
                        self.scopes.push();
                        // bind self
                        if let Some(st) = &self.current_self_ty {
                            self.scopes.define("self".to_string(), st.clone());
                        }
                        // bind params
                        for param in &method.params {
                            if let MethodParam::Typed(p) = param {
                                let pty = resolve_type(&p.ty, &self.current_generics);
                                self.scopes.define(p.name.clone(), pty);
                            }
                        }
                        // bind fields of self
                        if let Some(ci) = self.globals.classes.get(name) {
                            for (fname, fty) in &ci.fields {
                                self.scopes.define(fname.clone(), fty.clone());
                            }
                        }
                        self.check_stmt(body);
                        self.scopes.pop();
                        self.current_generics.clear();
                    }
                }
                self.current_self_ty = None;
                let _ = (fields, loc);
            }
        }
    }

    fn check_stmt(&mut self, stmt: &Stmt) {
        match stmt {
            Stmt::Block(stmts, _) => {
                self.scopes.push();
                for s in stmts { self.check_stmt(s); }
                self.scopes.pop();
            }
            Stmt::Let(ty, name, init, loc) => {
                let declared_ty = resolve_type(ty, &self.current_generics);
                if let Some(init_expr) = init {
                    let init_ty = self.check_expr(init_expr);
                    if !self.types_compatible(&declared_ty, &init_ty) && !init_ty.is_error() {
                        self.diagnostics.push(Diagnostic::error(
                            self.span(loc),
                            format!("type mismatch: variable '{}' declared as '{}' but assigned '{}'",
                                    name, declared_ty, init_ty),
                        ));
                    }
                }
                self.scopes.define(name.clone(), declared_ty);
            }
            Stmt::Expr(e, _) => { self.check_expr(e); }
            Stmt::Return(expr, loc) => {
                let ty = if let Some(e) = expr {
                    self.check_expr(e)
                } else {
                    Ty::Void
                };
                if !self.types_compatible(&self.current_return_ty.clone(), &ty) && !ty.is_error() {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("return type mismatch: expected '{}', got '{}'", self.current_return_ty, ty),
                    ));
                }
            }
            Stmt::If(cond, then, els, loc) => {
                let cty = self.check_expr(cond);
                if !matches!(cty, Ty::Bool | Ty::Int | Ty::Error) {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("condition must be bool or int, got '{}'", cty),
                    ));
                }
                self.check_stmt(then);
                if let Some(e) = els { self.check_stmt(e); }
            }
            Stmt::While(cond, body, loc) => {
                let cty = self.check_expr(cond);
                if !matches!(cty, Ty::Bool | Ty::Int | Ty::Error) {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(loc),
                        format!("while condition must be bool or int, got '{}'", cty),
                    ));
                }
                self.check_stmt(body);
            }
            Stmt::For(init, cond, step, body, loc) => {
                self.scopes.push();
                self.check_stmt(init);
                let cty = self.check_expr(cond);
                if !matches!(cty, Ty::Bool | Ty::Int | Ty::Error) {
                    self.diagnostics.push(Diagnostic::error(self.span(loc), "for condition must be bool or int"));
                }
                self.check_expr(step);
                self.check_stmt(body);
                self.scopes.pop();
            }
            Stmt::Match(expr, arms, _) => {
                self.check_expr(expr);
                for arm in arms { self.check_stmt(&arm.body); }
            }
            Stmt::Free(e, _) => { self.check_expr(e); }
            Stmt::Break(_) | Stmt::Continue(_) => {}
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Ty {
        match expr {
            Expr::IntLit(_, _)    => Ty::Int,
            Expr::FloatLit(_, _)  => Ty::Float,
            Expr::StringLit(_, _) => Ty::Str,
            Expr::CharLit(_, _)   => Ty::Char,
            Expr::BoolLit(_, _)   => Ty::Bool,
            Expr::Null(_)         => Ty::Null,
            Expr::SelfExpr(_) => {
                self.current_self_ty.clone().unwrap_or(Ty::Error)
            }
            Expr::Ident(name, loc) => {
                if let Some(sym) = self.scopes.lookup(name) {
                    sym.ty.clone()
                } else {
                    self.error(loc, format!("undefined variable '{}'", name))
                }
            }
            Expr::BinOp(lhs, op, rhs, loc) => {
                let lt = self.check_expr(lhs);
                let rt = self.check_expr(rhs);
                self.check_binop(op, &lt, &rt, loc)
            }
            Expr::UnaryOp(op, e, _) => {
                let ty = self.check_expr(e);
                match op {
                    UnaryOp::Neg | UnaryOp::BitNot => ty,
                    UnaryOp::Not => Ty::Bool,
                }
            }
            Expr::Assign(lhs, _, rhs, _) => {
                let _lt = self.check_expr(lhs);
                let rt = self.check_expr(rhs);
                rt
            }
            Expr::Ternary(cond, then, els, _) => {
                self.check_expr(cond);
                let tt = self.check_expr(then);
                self.check_expr(els);
                tt
            }
            Expr::Field(obj, field, loc) => {
                let obj_ty = self.check_expr(obj);
                self.resolve_field(&obj_ty, field, loc)
            }
            Expr::MethodCall(obj, method, args, loc) => {
                let obj_ty = self.check_expr(obj);
                for a in args { self.check_expr(a); }
                self.resolve_method(&obj_ty, method, loc)
            }
            Expr::Call(callee, args, loc) => {
                let cty = self.check_expr(callee);
                for a in args { self.check_expr(a); }
                match cty {
                    Ty::Fn(_, ret) => *ret,
                    Ty::Error => Ty::Error,
                    _ => self.error(loc, format!("'{}' is not callable", cty)),
                }
            }
            Expr::GenericCall(callee, _, args, loc) => {
                let cty = self.check_expr(callee);
                for a in args { self.check_expr(a); }
                match cty {
                    Ty::Fn(_, ret) => *ret,
                    Ty::Error => Ty::Error,
                    _ => self.error(loc, "expected a function in generic call"),
                }
            }
            Expr::ClassNew(name, _, args, loc) => {
                for a in args { self.check_expr(a); }
                if self.globals.classes.contains_key(name) {
                    Ty::Named(name.clone(), Vec::new())
                } else {
                    self.error(loc, format!("unknown class '{}'", name))
                }
            }
            Expr::StructInit(name, fields, loc) => {
                for (_, val) in fields { self.check_expr(val); }
                if self.globals.structs.contains_key(name) || self.globals.classes.contains_key(name) {
                    Ty::Named(name.clone(), Vec::new())
                } else {
                    self.error(loc, format!("unknown struct '{}' in struct initializer", name))
                }
            }
            Expr::ArrayLit(elems, _) => {
                let elem_ty = elems.first().map(|e| self.check_expr(e)).unwrap_or(Ty::Void);
                for e in elems.iter().skip(1) { self.check_expr(e); }
                Ty::Array(Box::new(elem_ty))
            }
            Expr::Index(arr, idx, _) => {
                let aty = self.check_expr(arr);
                self.check_expr(idx);
                match aty {
                    Ty::Array(elem) => *elem,
                    Ty::Ptr(inner) => *inner,
                    Ty::Error => Ty::Error,
                    _ => Ty::Error,
                }
            }
            Expr::Deref(e, _) => {
                let ty = self.check_expr(e);
                match ty {
                    Ty::Ptr(inner) => *inner,
                    Ty::Error => Ty::Error,
                    t => t, // attempt deref of non-ptr: recover
                }
            }
            Expr::AddrOf(e, _) => {
                let ty = self.check_expr(e);
                Ty::Ptr(Box::new(ty))
            }
            Expr::Closure(params, ret, _, _) => {
                let param_tys: Vec<Ty> = params.iter().map(|p| resolve_type(&p.ty, &self.current_generics)).collect();
                let ret_ty = ret.as_ref().map(|r| resolve_type(r, &self.current_generics)).unwrap_or(Ty::Void);
                Ty::Fn(param_tys, Box::new(ret_ty))
            }
            Expr::Malloc(ty, _) => {
                let inner = resolve_type(ty, &self.current_generics);
                Ty::Ptr(Box::new(inner))
            }
            Expr::Free(e, _) => {
                self.check_expr(e);
                Ty::Void
            }
            Expr::Cast(_, ty, _) => resolve_type(ty, &self.current_generics),
        }
    }

    fn check_binop(&mut self, op: &BinOp, lt: &Ty, _rt: &Ty, loc: &Loc) -> Ty {
        use BinOp::*;
        match op {
            Add | Sub | Mul | Div | Mod | BitAnd | BitOr | BitXor | Shl | Shr => {
                if lt.is_numeric() || lt.is_error() { lt.clone() } else { self.error(loc, format!("numeric operands required, got '{}'", lt)) }
            }
            And | Or => Ty::Bool,
            Eq | Ne | Lt | Le | Gt | Ge => Ty::Bool,
            Range => Ty::Named("range".to_string(), Vec::new()),
        }
    }

    fn resolve_field(&mut self, ty: &Ty, field: &str, loc: &Loc) -> Ty {
        match ty {
            Ty::Named(name, _) => {
                if let Some(si) = self.globals.structs.get(name) {
                    return si.fields.iter().find(|(n, _)| n == field).map(|(_, t)| t.clone())
                        .unwrap_or_else(|| self.error(loc, format!("struct '{}' has no field '{}'", name, field)));
                }
                if let Some(ci) = self.globals.classes.get(name) {
                    return ci.fields.iter().find(|(n, _)| n == field).map(|(_, t)| t.clone())
                        .unwrap_or_else(|| self.error(loc, format!("class '{}' has no field '{}'", name, field)));
                }
                self.error(loc, format!("unknown type '{}'", name))
            }
            Ty::Ptr(inner) => self.resolve_field(inner, field, loc),
            Ty::Error => Ty::Error,
            _ => self.error(loc, format!("'{}' is not a struct or class", ty)),
        }
    }

    fn resolve_method(&mut self, ty: &Ty, method: &str, loc: &Loc) -> Ty {
        match ty {
            Ty::Named(name, _) => {
                if let Some(ci) = self.globals.classes.get(name.as_str()) {
                    return ci.methods.iter().find(|m| m.name == method)
                        .map(|m| m.ret.clone())
                        .unwrap_or_else(|| {
                            // Check base class
                            if let Some(base_name) = &ci.base.clone() {
                                let base_ty = Ty::Named(base_name.clone(), Vec::new());
                                return self.resolve_method(&base_ty, method, loc);
                            }
                            self.error(loc, format!("class '{}' has no method '{}'", name, method))
                        });
                }
                self.error(loc, format!("'{}' is not a class", name))
            }
            Ty::Ptr(inner) => self.resolve_method(inner, method, loc),
            Ty::Str => Ty::Int, // string methods return int for length etc.
            Ty::Error => Ty::Error,
            _ => self.error(loc, format!("'{}' has no methods", ty)),
        }
    }

    fn types_compatible(&self, expected: &Ty, actual: &Ty) -> bool {
        if expected == actual { return true; }
        matches!((expected, actual),
            (Ty::Int, Ty::Char) | (Ty::Char, Ty::Int) |
            (Ty::Int, Ty::Bool) | (Ty::Bool, Ty::Int) |
            (Ty::Float, Ty::Int) | (Ty::Int, Ty::Float) |
            (Ty::Ptr(_), Ty::Null) | (Ty::Null, Ty::Ptr(_))
        ) || expected.is_error() || actual.is_error()
            || matches!(expected, Ty::Generic(_)) || matches!(actual, Ty::Generic(_))
    }
}
