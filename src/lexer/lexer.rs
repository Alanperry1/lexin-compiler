use super::token::{SpannedToken, Token};
use crate::error::{Diagnostic, DiagnosticBag, Span};

/// Hand-written char-by-char tokenizer for Lexin source code.
pub struct Lexer<'src> {
    src: &'src [char],
    pos: usize,
    line: usize,
    col: usize,
    file: String,
    pub diagnostics: DiagnosticBag,
}

impl<'src> Lexer<'src> {
    pub fn new(src: &'src [char], file: impl Into<String>) -> Self {
        Lexer { src, pos: 0, line: 1, col: 1, file: file.into(), diagnostics: DiagnosticBag::new() }
    }

    // ── internal helpers ──────────────────────────────────────────────

    fn peek(&self) -> Option<char> {
        self.src.get(self.pos).copied()
    }

    fn peek2(&self) -> Option<char> {
        self.src.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.src.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn span(&self) -> Span {
        Span::new(self.file.clone(), self.line, self.col)
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            // Skip whitespace
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.advance();
            }
            // Single-line comment //
            if self.peek() == Some('/') && self.peek2() == Some('/') {
                while self.peek().is_some() && self.peek() != Some('\n') {
                    self.advance();
                }
                continue;
            }
            // Block comment /* ... */
            if self.peek() == Some('/') && self.peek2() == Some('*') {
                self.advance(); // /
                self.advance(); // *
                loop {
                    if self.peek().is_none() {
                        self.diagnostics.push(Diagnostic::error(self.span(), "unterminated block comment"));
                        break;
                    }
                    if self.peek() == Some('*') && self.peek2() == Some('/') {
                        self.advance(); // *
                        self.advance(); // /
                        break;
                    }
                    self.advance();
                }
                continue;
            }
            break;
        }
    }

    fn read_string(&mut self) -> Token {
        let mut s = String::new();
        loop {
            match self.advance() {
                None => {
                    self.diagnostics.push(Diagnostic::error(self.span(), "unterminated string literal"));
                    break;
                }
                Some('"') => break,
                Some('\\') => {
                    match self.advance() {
                        Some('n') => s.push('\n'),
                        Some('t') => s.push('\t'),
                        Some('r') => s.push('\r'),
                        Some('\\') => s.push('\\'),
                        Some('"') => s.push('"'),
                        Some('0') => s.push('\0'),
                        Some(c) => {
                            self.diagnostics.push(Diagnostic::error(self.span(), format!("unknown escape '\\{}'", c)));
                            s.push(c);
                        }
                        None => {
                            self.diagnostics.push(Diagnostic::error(self.span(), "unexpected end of file in escape sequence"));
                        }
                    }
                }
                Some(c) => s.push(c),
            }
        }
        Token::StringLiteral(s)
    }

    fn read_char_literal(&mut self) -> Token {
        let ch = match self.advance() {
            Some('\\') => match self.advance() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('\\') => '\\',
                Some('\'') => '\'',
                Some('0') => '\0',
                Some(c) => c,
                None => '\0',
            },
            Some(c) => c,
            None => {
                self.diagnostics.push(Diagnostic::error(self.span(), "unterminated char literal"));
                '\0'
            }
        };
        if self.peek() != Some('\'') {
            self.diagnostics.push(Diagnostic::error(self.span(), "expected closing ' for char literal"));
        } else {
            self.advance();
        }
        Token::CharLiteral(ch)
    }

    fn read_number(&mut self, first: char) -> Token {
        let mut s = String::new();
        s.push(first);
        let mut is_float = false;
        while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
            s.push(self.advance().unwrap());
        }
        if self.peek() == Some('.') && matches!(self.peek2(), Some(c) if c.is_ascii_digit()) {
            is_float = true;
            s.push(self.advance().unwrap()); // '.'
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                s.push(self.advance().unwrap());
            }
        }
        // Optional exponent
        if matches!(self.peek(), Some('e') | Some('E')) {
            is_float = true;
            s.push(self.advance().unwrap());
            if matches!(self.peek(), Some('+') | Some('-')) {
                s.push(self.advance().unwrap());
            }
            while matches!(self.peek(), Some(c) if c.is_ascii_digit()) {
                s.push(self.advance().unwrap());
            }
        }
        if is_float {
            Token::FloatLiteral(s.parse().unwrap_or(0.0))
        } else {
            Token::IntLiteral(s.parse().unwrap_or(0))
        }
    }

    fn read_ident_or_keyword(&mut self, first: char) -> Token {
        let mut s = String::new();
        s.push(first);
        while matches!(self.peek(), Some(c) if c.is_alphanumeric() || c == '_') {
            s.push(self.advance().unwrap());
        }
        match s.as_str() {
            "int"       => Token::KwInt,
            "float"     => Token::KwFloat,
            "bool"      => Token::KwBool,
            "char"      => Token::KwChar,
            "string"    => Token::KwString,
            "void"      => Token::KwVoid,
            "fn"        => Token::KwFn,
            "struct"    => Token::KwStruct,
            "class"     => Token::KwClass,
            "extends"   => Token::KwExtends,
            "virtual"   => Token::KwVirtual,
            "override"  => Token::KwOverride,
            "self"      => Token::KwSelf,
            "new"       => Token::KwNew,
            "if"        => Token::KwIf,
            "else"      => Token::KwElse,
            "while"     => Token::KwWhile,
            "for"       => Token::KwFor,
            "return"    => Token::KwReturn,
            "match"     => Token::KwMatch,
            "break"     => Token::KwBreak,
            "continue"  => Token::KwContinue,
            "malloc"    => Token::KwMalloc,
            "free"      => Token::KwFree,
            "null"      => Token::KwNull,
            "true"      => Token::True,
            "false"     => Token::False,
            "_"         => Token::Underscore,
            _           => Token::Ident(s),
        }
    }

    fn next_token_inner(&mut self) -> Option<SpannedToken> {
        self.skip_whitespace_and_comments();
        let line = self.line;
        let col = self.col;
        let ch = self.advance()?;

        let tok = match ch {
            '"' => self.read_string(),
            '\'' => self.read_char_literal(),
            c if c.is_ascii_digit() => self.read_number(c),
            c if c.is_alphabetic() || c == '_' => self.read_ident_or_keyword(c),

            '+' => if self.peek() == Some('=') { self.advance(); Token::PlusEq } else { Token::Plus },
            '-' => {
                if self.peek() == Some('=') { self.advance(); Token::MinusEq }
                else if self.peek() == Some('>') { self.advance(); Token::Arrow }
                else { Token::Minus }
            }
            '*' => if self.peek() == Some('=') { self.advance(); Token::StarEq } else { Token::Star },
            '/' => if self.peek() == Some('=') { self.advance(); Token::SlashEq } else { Token::Slash },
            '%' => Token::Percent,
            '&' => if self.peek() == Some('&') { self.advance(); Token::AmpAmp } else { Token::Ampersand },
            '|' => if self.peek() == Some('|') { self.advance(); Token::PipePipe } else { Token::Pipe },
            '^' => Token::Caret,
            '~' => Token::Tilde,
            '!' => if self.peek() == Some('=') { self.advance(); Token::BangEq } else { Token::Bang },
            '=' => {
                if self.peek() == Some('=') { self.advance(); Token::EqEq }
                else if self.peek() == Some('>') { self.advance(); Token::FatArrow }
                else { Token::Eq }
            }
            '<' => {
                if self.peek() == Some('=') { self.advance(); Token::LtEq }
                else if self.peek() == Some('<') { self.advance(); Token::LtLt }
                else { Token::Lt }
            }
            '>' => {
                if self.peek() == Some('=') { self.advance(); Token::GtEq }
                else if self.peek() == Some('>') { self.advance(); Token::GtGt }
                else { Token::Gt }
            }
            '.' => if self.peek() == Some('.') { self.advance(); Token::DotDot } else { Token::Dot },
            ':' => if self.peek() == Some(':') { self.advance(); Token::ColonColon } else { Token::Colon },
            ';' => Token::Semicolon,
            ',' => Token::Comma,
            '?' => Token::Question,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            c => {
                self.diagnostics.push(Diagnostic::error(
                    Span::new(self.file.clone(), line, col),
                    format!("unexpected character '{}'", c),
                ));
                return self.next_token_inner();
            }
        };
        Some(SpannedToken { token: tok, line, col })
    }

    /// Tokenize the entire source and return the token stream (ending with EOF).
    pub fn tokenize(mut self) -> (Vec<SpannedToken>, DiagnosticBag) {
        let mut tokens = Vec::new();
        while let Some(tok) = self.next_token_inner() {
            tokens.push(tok);
        }
        let eof_line = self.line;
        let eof_col = self.col;
        tokens.push(SpannedToken { token: Token::Eof, line: eof_line, col: eof_col });
        (tokens, self.diagnostics)
    }
}
