/// All tokens in the Lexin language.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // ── Literals ──────────────────────────────────────────────
    IntLiteral(i64),
    FloatLiteral(f64),
    StringLiteral(String),
    CharLiteral(char),
    True,
    False,

    // ── Identifiers ───────────────────────────────────────────
    Ident(String),

    // ── Primitive type keywords ───────────────────────────────
    KwInt,
    KwFloat,
    KwBool,
    KwChar,
    KwString,
    KwVoid,

    // ── Declaration keywords ──────────────────────────────────
    KwFn,
    KwStruct,
    KwClass,
    KwExtends,
    KwVirtual,
    KwOverride,
    KwSelf,
    KwNew,

    // ── Control-flow keywords ─────────────────────────────────
    KwIf,
    KwElse,
    KwWhile,
    KwFor,
    KwReturn,
    KwMatch,
    KwBreak,
    KwContinue,

    // ── Memory keywords ───────────────────────────────────────
    KwMalloc,
    KwFree,
    KwNull,

    // ── Operators ─────────────────────────────────────────────
    Plus,        // +
    Minus,       // -
    Star,        // *
    Slash,       // /
    Percent,     // %
    Ampersand,   // &
    Pipe,        // |
    Caret,       // ^
    Tilde,       // ~
    Bang,        // !
    Eq,          // =
    EqEq,        // ==
    BangEq,      // !=
    Lt,          // <
    LtEq,        // <=
    Gt,          // >
    GtEq,        // >=
    AmpAmp,      // &&
    PipePipe,    // ||
    LtLt,        // <<
    GtGt,        // >>
    PlusEq,      // +=
    MinusEq,     // -=
    StarEq,      // *=
    SlashEq,     // /=
    Arrow,       // ->
    FatArrow,    // =>
    DotDot,      // .. (range)
    Dot,         // .
    ColonColon,  // ::
    Colon,       // :
    Semicolon,   // ;
    Comma,       // ,
    Question,    // ?
    Underscore,  // _

    // ── Delimiters ────────────────────────────────────────────
    LParen,      // (
    RParen,      // )
    LBrace,      // {
    RBrace,      // }
    LBracket,    // [
    RBracket,    // ]

    // ── Special ───────────────────────────────────────────────
    Eof,
}

impl std::fmt::Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::IntLiteral(n) => write!(f, "{}", n),
            Token::FloatLiteral(n) => write!(f, "{}", n),
            Token::StringLiteral(s) => write!(f, "\"{}\"", s),
            Token::CharLiteral(c) => write!(f, "'{}'", c),
            Token::Ident(s) => write!(f, "{}", s),
            Token::True => write!(f, "true"),
            Token::False => write!(f, "false"),
            Token::KwInt => write!(f, "int"),
            Token::KwFloat => write!(f, "float"),
            Token::KwBool => write!(f, "bool"),
            Token::KwChar => write!(f, "char"),
            Token::KwString => write!(f, "string"),
            Token::KwVoid => write!(f, "void"),
            Token::KwFn => write!(f, "fn"),
            Token::KwStruct => write!(f, "struct"),
            Token::KwClass => write!(f, "class"),
            Token::KwExtends => write!(f, "extends"),
            Token::KwVirtual => write!(f, "virtual"),
            Token::KwOverride => write!(f, "override"),
            Token::KwSelf => write!(f, "self"),
            Token::KwNew => write!(f, "new"),
            Token::KwIf => write!(f, "if"),
            Token::KwElse => write!(f, "else"),
            Token::KwWhile => write!(f, "while"),
            Token::KwFor => write!(f, "for"),
            Token::KwReturn => write!(f, "return"),
            Token::KwMatch => write!(f, "match"),
            Token::KwBreak => write!(f, "break"),
            Token::KwContinue => write!(f, "continue"),
            Token::KwMalloc => write!(f, "malloc"),
            Token::KwFree => write!(f, "free"),
            Token::KwNull => write!(f, "null"),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Ampersand => write!(f, "&"),
            Token::Pipe => write!(f, "|"),
            Token::Caret => write!(f, "^"),
            Token::Tilde => write!(f, "~"),
            Token::Bang => write!(f, "!"),
            Token::Eq => write!(f, "="),
            Token::EqEq => write!(f, "=="),
            Token::BangEq => write!(f, "!="),
            Token::Lt => write!(f, "<"),
            Token::LtEq => write!(f, "<="),
            Token::Gt => write!(f, ">"),
            Token::GtEq => write!(f, ">="),
            Token::AmpAmp => write!(f, "&&"),
            Token::PipePipe => write!(f, "||"),
            Token::LtLt => write!(f, "<<"),
            Token::GtGt => write!(f, ">>"),
            Token::PlusEq => write!(f, "+="),
            Token::MinusEq => write!(f, "-="),
            Token::StarEq => write!(f, "*="),
            Token::SlashEq => write!(f, "/="),
            Token::Arrow => write!(f, "->"),
            Token::FatArrow => write!(f, "=>"),
            Token::DotDot => write!(f, ".."),
            Token::Dot => write!(f, "."),
            Token::ColonColon => write!(f, "::"),
            Token::Colon => write!(f, ":"),
            Token::Semicolon => write!(f, ";"),
            Token::Comma => write!(f, ","),
            Token::Question => write!(f, "?"),
            Token::Underscore => write!(f, "_"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::LBracket => write!(f, "["),
            Token::RBracket => write!(f, "]"),
            Token::Eof => write!(f, "<EOF>"),
        }
    }
}

/// A token together with its source span.
#[derive(Debug, Clone)]
pub struct SpannedToken {
    pub token: Token,
    pub line: usize,
    pub col: usize,
}
