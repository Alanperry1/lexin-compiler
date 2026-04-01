use crate::error::{Diagnostic, DiagnosticBag, Span};
use crate::lexer::token::{SpannedToken, Token};
use super::ast::*;

/// Recursive-descent + Pratt parser for Lexin.
pub struct Parser {
    tokens: Vec<SpannedToken>,
    pos: usize,
    file: String,
    pub diagnostics: DiagnosticBag,
}

impl Parser {
    pub fn new(tokens: Vec<SpannedToken>, file: impl Into<String>) -> Self {
        Parser { tokens, pos: 0, file: file.into(), diagnostics: DiagnosticBag::new() }
    }

    // ── token navigation ──────────────────────────────────────────────

    fn peek(&self) -> &Token {
        &self.tokens[self.pos].token
    }

    fn peek_tok(&self) -> &SpannedToken {
        &self.tokens[self.pos]
    }

    fn peek2(&self) -> &Token {
        if self.pos + 1 < self.tokens.len() {
            &self.tokens[self.pos + 1].token
        } else {
            &Token::Eof
        }
    }

    fn loc(&self) -> Loc {
        let t = self.peek_tok();
        Loc::new(t.line, t.col)
    }

    fn span(&self) -> Span {
        let t = self.peek_tok();
        Span::new(self.file.clone(), t.line, t.col)
    }

    fn advance(&mut self) -> &SpannedToken {
        let t = &self.tokens[self.pos];
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        t
    }

    fn expect(&mut self, expected: &Token) -> bool {
        if self.peek() == expected {
            self.advance();
            true
        } else {
            self.diagnostics.push(Diagnostic::error(
                self.span(),
                format!("expected '{}', found '{}'", expected, self.peek()),
            ));
            false
        }
    }

    fn expect_ident(&mut self) -> String {
        if let Token::Ident(s) = self.peek().clone() {
            self.advance();
            s
        } else {
            self.diagnostics.push(Diagnostic::error(
                self.span(),
                format!("expected identifier, found '{}'", self.peek()),
            ));
            "<error>".to_string()
        }
    }

    fn eat(&mut self, tok: &Token) -> bool {
        if self.peek() == tok {
            self.advance();
            true
        } else {
            false
        }
    }

    fn at_sync_point(&self) -> bool {
        matches!(self.peek(), Token::KwFn | Token::KwClass | Token::KwStruct | Token::Eof | Token::RBrace)
    }

    // ── generics ──────────────────────────────────────────────────────

    fn parse_generic_params(&mut self) -> Vec<String> {
        let mut params = Vec::new();
        if self.peek() == &Token::Lt {
            self.advance();
            loop {
                if self.peek() == &Token::Gt || self.peek() == &Token::Eof {
                    break;
                }
                params.push(self.expect_ident());
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::Gt);
        }
        params
    }

    fn parse_generic_args(&mut self) -> Vec<TypeExpr> {
        let mut args = Vec::new();
        if self.peek() == &Token::Lt {
            self.advance();
            loop {
                if self.peek() == &Token::Gt || self.peek() == &Token::Eof {
                    break;
                }
                args.push(self.parse_type());
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::Gt);
        }
        args
    }

    // ── type expressions ──────────────────────────────────────────────

    fn parse_type(&mut self) -> TypeExpr {
        let loc = self.loc();
        // Pointer
        if self.eat(&Token::Star) {
            let inner = self.parse_type();
            return TypeExpr::Ptr(Box::new(inner), loc);
        }
        // fn type: fn(T, U) -> R
        if self.eat(&Token::KwFn) {
            self.expect(&Token::LParen);
            let mut params = Vec::new();
            while self.peek() != &Token::RParen && self.peek() != &Token::Eof {
                params.push(self.parse_type());
                if !self.eat(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::RParen);
            self.expect(&Token::Arrow);
            let ret = self.parse_type();
            return TypeExpr::Fn(params, Box::new(ret), loc);
        }
        let name = match self.peek().clone() {
            Token::KwInt    => { self.advance(); "int".to_string() }
            Token::KwFloat  => { self.advance(); "float".to_string() }
            Token::KwBool   => { self.advance(); "bool".to_string() }
            Token::KwChar   => { self.advance(); "char".to_string() }
            Token::KwString => { self.advance(); "string".to_string() }
            Token::KwVoid   => { self.advance(); return TypeExpr::Void(loc); }
            Token::Ident(s) => { self.advance(); s }
            _ => {
                self.diagnostics.push(Diagnostic::error(self.span(), format!("expected type, found '{}'", self.peek())));
                return TypeExpr::Named("<error>".to_string(), loc);
            }
        };
        let generics = self.parse_generic_args();
        if generics.is_empty() {
            TypeExpr::Named(name, loc)
        } else {
            TypeExpr::Generic(name, generics, loc)
        }
    }

    // ── patterns ─────────────────────────────────────────────────────

    fn parse_pattern(&mut self) -> Pattern {
        let loc = self.loc();
        match self.peek().clone() {
            Token::Underscore => { self.advance(); Pattern::Wildcard(loc) }
            Token::KwNull => { self.advance(); Pattern::Null(loc) }
            Token::True  => { self.advance(); Pattern::BoolLit(true, loc) }
            Token::False => { self.advance(); Pattern::BoolLit(false, loc) }
            Token::StringLiteral(s) => { self.advance(); Pattern::StringLit(s, loc) }
            Token::CharLiteral(c) => { self.advance(); Pattern::CharLit(c, loc) }
            Token::IntLiteral(n) => {
                self.advance();
                if self.eat(&Token::DotDot) {
                    if let Token::IntLiteral(end) = self.peek().clone() {
                        self.advance();
                        return Pattern::Range(n, end, loc);
                    }
                }
                Pattern::IntLit(n, loc)
            }
            Token::FloatLiteral(f) => { self.advance(); Pattern::FloatLit(f, loc) }
            Token::Ident(s) => {
                self.advance();
                // Struct pattern: Foo { fields }
                if self.peek() == &Token::LBrace {
                    self.advance();
                    let mut fields = Vec::new();
                    while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
                        let fname = self.expect_ident();
                        let pat = if self.eat(&Token::Colon) {
                            self.parse_pattern()
                        } else {
                            Pattern::Ident(fname.clone(), loc.clone())
                        };
                        fields.push((fname, pat));
                        if !self.eat(&Token::Comma) { break; }
                    }
                    self.expect(&Token::RBrace);
                    Pattern::Struct(s, fields, loc)
                } else {
                    Pattern::Ident(s, loc)
                }
            }
            _ => {
                self.diagnostics.push(Diagnostic::error(self.span(), format!("expected pattern, found '{}'", self.peek())));
                Pattern::Wildcard(loc)
            }
        }
    }

    // ── expressions (Pratt parser) ────────────────────────────────────

    fn parse_expr(&mut self) -> Expr {
        self.parse_assign()
    }

    fn parse_assign(&mut self) -> Expr {
        let loc = self.loc();
        let lhs = self.parse_ternary();
        let op = match self.peek() {
            Token::Eq      => Some(AssignOp::Assign),
            Token::PlusEq  => Some(AssignOp::AddAssign),
            Token::MinusEq => Some(AssignOp::SubAssign),
            Token::StarEq  => Some(AssignOp::MulAssign),
            Token::SlashEq => Some(AssignOp::DivAssign),
            _ => None,
        };
        if let Some(op) = op {
            self.advance();
            let rhs = self.parse_assign();
            return Expr::Assign(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_ternary(&mut self) -> Expr {
        let loc = self.loc();
        let cond = self.parse_or();
        if self.eat(&Token::Question) {
            let then = self.parse_expr();
            self.expect(&Token::Colon);
            let els = self.parse_ternary();
            return Expr::Ternary(Box::new(cond), Box::new(then), Box::new(els), loc);
        }
        cond
    }

    fn parse_or(&mut self) -> Expr {
        let mut lhs = self.parse_and();
        while self.peek() == &Token::PipePipe {
            let loc = self.loc();
            self.advance();
            let rhs = self.parse_and();
            lhs = Expr::BinOp(Box::new(lhs), BinOp::Or, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_and(&mut self) -> Expr {
        let mut lhs = self.parse_bitor();
        while self.peek() == &Token::AmpAmp {
            let loc = self.loc();
            self.advance();
            let rhs = self.parse_bitor();
            lhs = Expr::BinOp(Box::new(lhs), BinOp::And, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_bitor(&mut self) -> Expr {
        let mut lhs = self.parse_bitxor();
        while self.peek() == &Token::Pipe {
            let loc = self.loc();
            self.advance();
            let rhs = self.parse_bitxor();
            lhs = Expr::BinOp(Box::new(lhs), BinOp::BitOr, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_bitxor(&mut self) -> Expr {
        let mut lhs = self.parse_bitand();
        while self.peek() == &Token::Caret {
            let loc = self.loc();
            self.advance();
            let rhs = self.parse_bitand();
            lhs = Expr::BinOp(Box::new(lhs), BinOp::BitXor, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_bitand(&mut self) -> Expr {
        let mut lhs = self.parse_equality();
        while self.peek() == &Token::Ampersand {
            let loc = self.loc();
            self.advance();
            let rhs = self.parse_equality();
            lhs = Expr::BinOp(Box::new(lhs), BinOp::BitAnd, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_equality(&mut self) -> Expr {
        let mut lhs = self.parse_comparison();
        loop {
            let loc = self.loc();
            let op = match self.peek() {
                Token::EqEq  => BinOp::Eq,
                Token::BangEq => BinOp::Ne,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_comparison();
            lhs = Expr::BinOp(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_comparison(&mut self) -> Expr {
        let mut lhs = self.parse_shift();
        loop {
            let loc = self.loc();
            let op = match self.peek() {
                Token::Lt   => BinOp::Lt,
                Token::LtEq => BinOp::Le,
                Token::Gt   => BinOp::Gt,
                Token::GtEq => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_shift();
            lhs = Expr::BinOp(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_shift(&mut self) -> Expr {
        let mut lhs = self.parse_additive();
        loop {
            let loc = self.loc();
            let op = match self.peek() {
                Token::LtLt => BinOp::Shl,
                Token::GtGt => BinOp::Shr,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_additive();
            lhs = Expr::BinOp(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_additive(&mut self) -> Expr {
        let mut lhs = self.parse_multiplicative();
        loop {
            let loc = self.loc();
            let op = match self.peek() {
                Token::Plus  => BinOp::Add,
                Token::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_multiplicative();
            lhs = Expr::BinOp(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_multiplicative(&mut self) -> Expr {
        let mut lhs = self.parse_range();
        loop {
            let loc = self.loc();
            let op = match self.peek() {
                Token::Star    => BinOp::Mul,
                Token::Slash   => BinOp::Div,
                Token::Percent => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let rhs = self.parse_range();
            lhs = Expr::BinOp(Box::new(lhs), op, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_range(&mut self) -> Expr {
        let loc = self.loc();
        let lhs = self.parse_unary();
        if self.eat(&Token::DotDot) {
            let rhs = self.parse_unary();
            return Expr::BinOp(Box::new(lhs), BinOp::Range, Box::new(rhs), loc);
        }
        lhs
    }

    fn parse_unary(&mut self) -> Expr {
        let loc = self.loc();
        match self.peek().clone() {
            Token::Bang  => { self.advance(); let e = self.parse_unary(); Expr::UnaryOp(UnaryOp::Not, Box::new(e), loc) }
            Token::Minus => { self.advance(); let e = self.parse_unary(); Expr::UnaryOp(UnaryOp::Neg, Box::new(e), loc) }
            Token::Tilde => { self.advance(); let e = self.parse_unary(); Expr::UnaryOp(UnaryOp::BitNot, Box::new(e), loc) }
            Token::Star  => { self.advance(); let e = self.parse_unary(); Expr::Deref(Box::new(e), loc) }
            Token::Ampersand => { self.advance(); let e = self.parse_unary(); Expr::AddrOf(Box::new(e), loc) }
            Token::KwFree => {
                self.advance();
                self.expect(&Token::LParen);
                let e = self.parse_expr();
                self.expect(&Token::RParen);
                Expr::Free(Box::new(e), loc)
            }
            Token::KwMalloc => {
                self.advance();
                self.expect(&Token::LParen);
                let ty = self.parse_type();
                self.expect(&Token::RParen);
                Expr::Malloc(Box::new(ty), loc)
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Expr {
        let mut base = self.parse_primary();
        loop {
            let loc = self.loc();
            match self.peek() {
                Token::Dot => {
                    self.advance();
                    if self.peek() == &Token::KwNew {
                        // obj.new() — treat as method "new" (uncommon; keep for completeness)
                        self.advance();
                        let args = self.parse_arg_list();
                        base = Expr::MethodCall(Box::new(base), "new".to_string(), args, loc);
                    } else {
                        let name = self.expect_ident();
                        if self.peek() == &Token::LParen {
                            let args = self.parse_arg_list();
                            base = Expr::MethodCall(Box::new(base), name, args, loc);
                        } else {
                            base = Expr::Field(Box::new(base), name, loc);
                        }
                    }
                }
                Token::LBracket => {
                    self.advance();
                    let idx = self.parse_expr();
                    self.expect(&Token::RBracket);
                    base = Expr::Index(Box::new(base), Box::new(idx), loc);
                }
                Token::LParen => {
                    let args = self.parse_arg_list();
                    base = Expr::Call(Box::new(base), args, loc);
                }
                // Generic call: f::<T>(args)
                Token::ColonColon if self.peek2() == &Token::Lt => {
                    self.advance(); // ::
                    let generics = self.parse_generic_args();
                    let args = self.parse_arg_list();
                    base = Expr::GenericCall(Box::new(base), generics, args, loc);
                }
                _ => break,
            }
        }
        base
    }

    fn parse_arg_list(&mut self) -> Vec<Expr> {
        self.expect(&Token::LParen);
        let mut args = Vec::new();
        while self.peek() != &Token::RParen && self.peek() != &Token::Eof {
            args.push(self.parse_expr());
            if !self.eat(&Token::Comma) {
                break;
            }
        }
        self.expect(&Token::RParen);
        args
    }

    fn parse_primary(&mut self) -> Expr {
        let loc = self.loc();
        match self.peek().clone() {
            Token::IntLiteral(n)    => { self.advance(); Expr::IntLit(n, loc) }
            Token::FloatLiteral(f)  => { self.advance(); Expr::FloatLit(f, loc) }
            Token::StringLiteral(s) => { self.advance(); Expr::StringLit(s, loc) }
            Token::CharLiteral(c)   => { self.advance(); Expr::CharLit(c, loc) }
            Token::True             => { self.advance(); Expr::BoolLit(true, loc) }
            Token::False            => { self.advance(); Expr::BoolLit(false, loc) }
            Token::KwNull           => { self.advance(); Expr::Null(loc) }
            Token::KwSelf           => { self.advance(); Expr::SelfExpr(loc) }

            // Grouped expression or cast
            Token::LParen => {
                self.advance();
                let e = self.parse_expr();
                self.expect(&Token::RParen);
                e
            }

            // Array literal
            Token::LBracket => {
                self.advance();
                let mut elems = Vec::new();
                while self.peek() != &Token::RBracket && self.peek() != &Token::Eof {
                    elems.push(self.parse_expr());
                    if !self.eat(&Token::Comma) { break; }
                }
                self.expect(&Token::RBracket);
                Expr::ArrayLit(elems, loc)
            }

            // Closure literal: fn(params) -> ret { body }
            Token::KwFn => {
                self.advance();
                self.expect(&Token::LParen);
                let params = self.parse_fn_params_typed();
                self.expect(&Token::RParen);
                let ret = if self.eat(&Token::Arrow) {
                    Some(Box::new(self.parse_type()))
                } else {
                    None
                };
                let body = self.parse_block();
                Expr::Closure(params, ret, Box::new(body), loc)
            }

            // new ClassName<T>(args)
            Token::KwNew => {
                self.advance();
                let name = self.expect_ident();
                let generics = self.parse_generic_args();
                let args = self.parse_arg_list();
                Expr::ClassNew(name, generics, args, loc)
            }

            // Ident — could be a struct init "Name { ... }"
            Token::Ident(s) => {
                self.advance();
                // struct init: Foo { field: val, ... }  only if next is LBrace and we see "ident :" or "}"
                if self.peek() == &Token::LBrace && self.is_struct_init() {
                    self.advance();
                    let mut fields = Vec::new();
                    while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
                        let fname = self.expect_ident();
                        self.expect(&Token::Colon);
                        let val = self.parse_expr();
                        fields.push((fname, val));
                        if !self.eat(&Token::Comma) { break; }
                    }
                    self.expect(&Token::RBrace);
                    Expr::StructInit(s, fields, loc)
                } else {
                    Expr::Ident(s, loc)
                }
            }

            _ => {
                self.diagnostics.push(Diagnostic::error(
                    self.span(),
                    format!("expected expression, found '{}'", self.peek()),
                ));
                // error recovery — return a dummy and skip if not at a sync point
                if !self.at_sync_point() {
                    self.advance();
                }
                Expr::IntLit(0, loc)
            }
        }
    }

    /// Lookahead heuristic: are we looking at a struct-init block?
    fn is_struct_init(&self) -> bool {
        // peek past '{' to see if we have 'ident :' or '}'
        if self.pos + 1 >= self.tokens.len() { return false; }
        let next = &self.tokens[self.pos + 1].token;
        matches!(next, Token::Ident(_) | Token::RBrace)
    }

    // ── statements ────────────────────────────────────────────────────

    fn parse_stmt(&mut self) -> Stmt {
        let loc = self.loc();
        match self.peek().clone() {
            // Variable declaration: type name [= expr];
            Token::KwInt | Token::KwFloat | Token::KwBool | Token::KwChar
            | Token::KwString | Token::KwVoid => {
                let ty = self.parse_type();
                self.parse_var_decl(ty)
            }
            // Ident followed by another ident → could be "MyType varname"
            Token::Ident(_) if self.is_type_decl() => {
                let ty = self.parse_type();
                self.parse_var_decl(ty)
            }
            // Pointer type decl: *Type varname
            Token::Star if self.pos + 2 < self.tokens.len() => {
                if self.is_ptr_type_decl() {
                    let ty = self.parse_type();
                    return self.parse_var_decl(ty);
                }
                self.parse_expr_stmt()
            }

            Token::KwReturn => {
                self.advance();
                if self.peek() == &Token::Semicolon {
                    self.advance();
                    return Stmt::Return(None, loc);
                }
                let e = self.parse_expr();
                self.expect(&Token::Semicolon);
                Stmt::Return(Some(Box::new(e)), loc)
            }
            Token::KwBreak => {
                self.advance();
                self.expect(&Token::Semicolon);
                Stmt::Break(loc)
            }
            Token::KwContinue => {
                self.advance();
                self.expect(&Token::Semicolon);
                Stmt::Continue(loc)
            }
            Token::KwIf => self.parse_if(),
            Token::KwWhile => self.parse_while(),
            Token::KwFor => self.parse_for(),
            Token::KwMatch => self.parse_match_stmt(),
            Token::LBrace => self.parse_block(),

            Token::KwFree => {
                self.advance();
                self.expect(&Token::LParen);
                let e = self.parse_expr();
                self.expect(&Token::RParen);
                self.expect(&Token::Semicolon);
                Stmt::Free(Box::new(e), loc)
            }

            Token::RBrace | Token::Eof => Stmt::Block(Vec::new(), loc),

            _ => self.parse_expr_stmt(),
        }
    }

    fn parse_var_decl(&mut self, ty: TypeExpr) -> Stmt {
        let loc = self.loc();
        let name = self.expect_ident();
        let init = if self.eat(&Token::Eq) {
            Some(Box::new(self.parse_expr()))
        } else {
            None
        };
        self.expect(&Token::Semicolon);
        Stmt::Let(ty, name, init, loc)
    }

    fn parse_expr_stmt(&mut self) -> Stmt {
        let loc = self.loc();
        let e = self.parse_expr();
        self.expect(&Token::Semicolon);
        Stmt::Expr(Box::new(e), loc)
    }

    fn parse_if(&mut self) -> Stmt {
        let loc = self.loc();
        self.expect(&Token::KwIf);
        self.expect(&Token::LParen);
        let cond = self.parse_expr();
        self.expect(&Token::RParen);
        let then = self.parse_block_or_stmt();
        let els = if self.eat(&Token::KwElse) {
            Some(Box::new(if self.peek() == &Token::KwIf {
                self.parse_if()
            } else {
                self.parse_block_or_stmt()
            }))
        } else {
            None
        };
        Stmt::If(Box::new(cond), Box::new(then), els, loc)
    }

    fn parse_while(&mut self) -> Stmt {
        let loc = self.loc();
        self.expect(&Token::KwWhile);
        self.expect(&Token::LParen);
        let cond = self.parse_expr();
        self.expect(&Token::RParen);
        let body = self.parse_block_or_stmt();
        Stmt::While(Box::new(cond), Box::new(body), loc)
    }

    fn parse_for(&mut self) -> Stmt {
        let loc = self.loc();
        self.expect(&Token::KwFor);
        self.expect(&Token::LParen);
        let init = self.parse_stmt();
        let cond = self.parse_expr();
        self.expect(&Token::Semicolon);
        let step = self.parse_expr();
        self.expect(&Token::RParen);
        let body = self.parse_block_or_stmt();
        Stmt::For(Box::new(init), Box::new(cond), Box::new(step), Box::new(body), loc)
    }

    fn parse_match_stmt(&mut self) -> Stmt {
        let loc = self.loc();
        self.expect(&Token::KwMatch);
        let expr = self.parse_expr();
        self.expect(&Token::LBrace);
        let mut arms = Vec::new();
        while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
            let aloc = self.loc();
            let pat = self.parse_pattern();
            self.expect(&Token::FatArrow);
            let body = if self.peek() == &Token::LBrace {
                self.parse_block()
            } else {
                let s = self.parse_stmt();
                s
            };
            arms.push(MatchArm { pattern: pat, body, loc: aloc });
            self.eat(&Token::Comma);
        }
        self.expect(&Token::RBrace);
        Stmt::Match(Box::new(expr), arms, loc)
    }

    fn parse_block(&mut self) -> Stmt {
        let loc = self.loc();
        self.expect(&Token::LBrace);
        let mut stmts = Vec::new();
        while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
            stmts.push(self.parse_stmt());
        }
        self.expect(&Token::RBrace);
        Stmt::Block(stmts, loc)
    }

    fn parse_block_or_stmt(&mut self) -> Stmt {
        if self.peek() == &Token::LBrace {
            self.parse_block()
        } else {
            self.parse_stmt()
        }
    }

    /// Heuristic: is the current position the start of a type-then-ident variable declaration?
    fn is_type_decl(&self) -> bool {
        // Ident (type) followed by Ident (varname) or Ident < (generic type)
        if let Token::Ident(_) = self.peek() {
            match self.peek2() {
                Token::Ident(_) => true,
                Token::Lt => {
                    // Could be generic type: MyType<T> varname
                    // This is an approximation.
                    true
                }
                Token::Star => true, // e.g. "MyType *ptr" (pointer to named type)
                _ => false,
            }
        } else {
            false
        }
    }

    fn is_ptr_type_decl(&self) -> bool {
        // *Type varname
        if self.peek() == &Token::Star {
            let saved = self.pos;
            // look ahead: skip *, then a type name, then check for ident
            let next = &self.tokens.get(saved + 1).map(|t| &t.token);
            matches!(next, Some(Token::KwInt) | Some(Token::KwFloat) | Some(Token::KwBool)
                | Some(Token::KwChar) | Some(Token::KwString) | Some(Token::Ident(_)))
        } else {
            false
        }
    }

    // ── function params ───────────────────────────────────────────────

    fn parse_fn_params_typed(&mut self) -> Vec<Param> {
        let mut params = Vec::new();
        while self.peek() != &Token::RParen && self.peek() != &Token::Eof {
            let loc = self.loc();
            let ty = self.parse_type();
            let name = self.expect_ident();
            params.push(Param { ty, name, loc });
            if !self.eat(&Token::Comma) { break; }
        }
        params
    }

    fn parse_method_params(&mut self) -> Vec<MethodParam> {
        let mut params = Vec::new();
        while self.peek() != &Token::RParen && self.peek() != &Token::Eof {
            let loc = self.loc();
            if self.peek() == &Token::KwSelf {
                self.advance();
                params.push(MethodParam::SelfParam(loc));
            } else {
                let ty = self.parse_type();
                let name = self.expect_ident();
                params.push(MethodParam::Typed(Param { ty, name, loc }));
            }
            if !self.eat(&Token::Comma) { break; }
        }
        params
    }

    // ── top-level items ───────────────────────────────────────────────

    fn parse_fn_decl(&mut self) -> Item {
        let loc = self.loc();
        self.expect(&Token::KwFn);
        let name = self.expect_ident();
        let generics = self.parse_generic_params();
        self.expect(&Token::LParen);
        let params = self.parse_fn_params_typed();
        self.expect(&Token::RParen);
        let ret = if self.eat(&Token::Arrow) {
            self.parse_type()
        } else {
            TypeExpr::Void(loc.clone())
        };
        let body = self.parse_block();
        Item::FnDecl { name, generics, params, ret, body, loc }
    }

    fn parse_struct_decl(&mut self) -> Item {
        let loc = self.loc();
        self.expect(&Token::KwStruct);
        let name = self.expect_ident();
        let generics = self.parse_generic_params();
        self.expect(&Token::LBrace);
        let mut fields = Vec::new();
        while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
            let floc = self.loc();
            let ty = self.parse_type();
            let fname = self.expect_ident();
            self.expect(&Token::Semicolon);
            fields.push(FieldDecl { ty, name: fname, loc: floc });
        }
        self.expect(&Token::RBrace);
        Item::StructDecl { name, generics, fields, loc }
    }

    fn parse_class_decl(&mut self) -> Item {
        let loc = self.loc();
        self.expect(&Token::KwClass);
        let name = self.expect_ident();
        let generics = self.parse_generic_params();
        let base = if self.eat(&Token::KwExtends) {
            Some(self.expect_ident())
        } else {
            None
        };
        self.expect(&Token::LBrace);
        let mut fields = Vec::new();
        let mut methods = Vec::new();
        while self.peek() != &Token::RBrace && self.peek() != &Token::Eof {
            let mloc = self.loc();
            let is_virtual = self.eat(&Token::KwVirtual);
            let is_override = self.eat(&Token::KwOverride);
            if self.peek() == &Token::KwFn {
                // method
                self.advance();
                let mname = self.expect_ident();
                let mgenerics = self.parse_generic_params();
                self.expect(&Token::LParen);
                let mparams = self.parse_method_params();
                self.expect(&Token::RParen);
                let mret = if self.eat(&Token::Arrow) {
                    self.parse_type()
                } else {
                    TypeExpr::Void(mloc.clone())
                };
                let mbody = if self.peek() == &Token::LBrace {
                    Some(self.parse_block())
                } else {
                    self.expect(&Token::Semicolon);
                    None
                };
                methods.push(MethodDecl {
                    is_virtual, is_override, name: mname, generics: mgenerics,
                    params: mparams, ret: mret, body: mbody, loc: mloc,
                });
            } else {
                // field
                let ty = self.parse_type();
                let fname = self.expect_ident();
                self.expect(&Token::Semicolon);
                fields.push(FieldDecl { ty, name: fname, loc: mloc });
            }
        }
        self.expect(&Token::RBrace);
        Item::ClassDecl { name, generics, base, fields, methods, loc }
    }

    // ── program ───────────────────────────────────────────────────────

    pub fn parse_program(&mut self) -> Program {
        let mut items = Vec::new();
        while self.peek() != &Token::Eof {
            let item = match self.peek() {
                Token::KwFn     => self.parse_fn_decl(),
                Token::KwStruct => self.parse_struct_decl(),
                Token::KwClass  => self.parse_class_decl(),
                _ => {
                    self.diagnostics.push(Diagnostic::error(
                        self.span(),
                        format!("expected top-level declaration (fn, struct, class), found '{}'", self.peek()),
                    ));
                    // Skip tokens until we find something we recognize
                    while !self.at_sync_point() {
                        self.advance();
                    }
                    continue;
                }
            };
            items.push(item);
        }
        Program { items }
    }
}
