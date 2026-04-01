/// Source location attached to every AST node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Loc {
    pub line: usize,
    pub col: usize,
}

impl Loc {
    pub fn new(line: usize, col: usize) -> Self {
        Loc { line, col }
    }
}

// ── Type expressions (syntactic) ──────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum TypeExpr {
    Named(String, Loc),                          // int, float, MyClass
    Generic(String, Vec<TypeExpr>, Loc),         // Vec<T>
    Ptr(Box<TypeExpr>, Loc),                     // *T
    Fn(Vec<TypeExpr>, Box<TypeExpr>, Loc),       // fn(A, B) -> R
    Void(Loc),
}

// ── Patterns (for match arms) ─────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Pattern {
    Wildcard(Loc),                                // _
    IntLit(i64, Loc),                             // 42
    FloatLit(f64, Loc),                           // 3.14
    StringLit(String, Loc),                       // "hello"
    CharLit(char, Loc),                           // 'a'
    BoolLit(bool, Loc),                           // true / false
    Ident(String, Loc),                           // bind to variable
    Range(i64, i64, Loc),                         // 1..10
    Struct(String, Vec<(String, Pattern)>, Loc),  // Point { x: 0, y }
    Null(Loc),
}

// ── Expressions ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Expr {
    // literals
    IntLit(i64, Loc),
    FloatLit(f64, Loc),
    StringLit(String, Loc),
    CharLit(char, Loc),
    BoolLit(bool, Loc),
    Null(Loc),

    // identifiers
    Ident(String, Loc),
    SelfExpr(Loc),

    // operators
    BinOp(Box<Expr>, BinOp, Box<Expr>, Loc),
    UnaryOp(UnaryOp, Box<Expr>, Loc),
    Assign(Box<Expr>, AssignOp, Box<Expr>, Loc),
    Ternary(Box<Expr>, Box<Expr>, Box<Expr>, Loc),

    // field / index access
    Field(Box<Expr>, String, Loc),       // expr.field
    Index(Box<Expr>, Box<Expr>, Loc),    // expr[idx]
    Deref(Box<Expr>, Loc),               // *expr
    AddrOf(Box<Expr>, Loc),              // &expr

    // calls
    Call(Box<Expr>, Vec<Expr>, Loc),                          // f(args)
    MethodCall(Box<Expr>, String, Vec<Expr>, Loc),            // obj.method(args)
    GenericCall(Box<Expr>, Vec<TypeExpr>, Vec<Expr>, Loc),    // f::<T>(args)

    // construction
    StructInit(String, Vec<(String, Expr)>, Loc),             // Point { x: 1, y: 2 }
    ClassNew(String, Vec<TypeExpr>, Vec<Expr>, Loc),          // new Dog<T>(args)
    ArrayLit(Vec<Expr>, Loc),                                 // [1, 2, 3]

    // closure: fn(params) -> ret { body }
    Closure(Vec<Param>, Option<Box<TypeExpr>>, Box<Stmt>, Loc),

    // memory
    Malloc(Box<TypeExpr>, Loc),         // malloc(T)
    Free(Box<Expr>, Loc),               // free(ptr)

    // cast
    Cast(Box<Expr>, Box<TypeExpr>, Loc), // (Type) expr
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod,
    And, Or,
    BitAnd, BitOr, BitXor, Shl, Shr,
    Eq, Ne, Lt, Le, Gt, Ge,
    Range, // ..
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryOp {
    Neg, Not, BitNot,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignOp {
    Assign, AddAssign, SubAssign, MulAssign, DivAssign,
}

// ── Statements ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Param {
    pub ty: TypeExpr,
    pub name: String,
    pub loc: Loc,
}

#[derive(Debug, Clone)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub body: Stmt,
    pub loc: Loc,
}

#[derive(Debug, Clone)]
pub enum Stmt {
    // variable declaration: int x = expr;  or  int x;
    Let(TypeExpr, String, Option<Box<Expr>>, Loc),

    // expression statement
    Expr(Box<Expr>, Loc),

    // control flow
    If(Box<Expr>, Box<Stmt>, Option<Box<Stmt>>, Loc),
    While(Box<Expr>, Box<Stmt>, Loc),
    For(Box<Stmt>, Box<Expr>, Box<Expr>, Box<Stmt>, Loc), // for(init; cond; step) body

    Return(Option<Box<Expr>>, Loc),
    Break(Loc),
    Continue(Loc),

    // block
    Block(Vec<Stmt>, Loc),

    // match statement
    Match(Box<Expr>, Vec<MatchArm>, Loc),

    // free statement (standalone)
    Free(Box<Expr>, Loc),
}

// ── Top-level items ───────────────────────────────────────────────────────────

/// A function parameter that may be "self".
#[derive(Debug, Clone)]
pub enum MethodParam {
    SelfParam(Loc),
    Typed(Param),
}

/// A method inside a class declaration.
#[derive(Debug, Clone)]
pub struct MethodDecl {
    pub is_virtual: bool,
    pub is_override: bool,
    pub name: String,
    pub generics: Vec<String>,
    pub params: Vec<MethodParam>,
    pub ret: TypeExpr,
    pub body: Option<Stmt>,   // None for abstract-like declarations
    pub loc: Loc,
}

/// A field inside a class or struct.
#[derive(Debug, Clone)]
pub struct FieldDecl {
    pub ty: TypeExpr,
    pub name: String,
    pub loc: Loc,
}

#[derive(Debug, Clone)]
pub enum Item {
    /// fn name<T>(params) -> ret { body }
    FnDecl {
        name: String,
        generics: Vec<String>,
        params: Vec<Param>,
        ret: TypeExpr,
        body: Stmt,
        loc: Loc,
    },
    /// struct Name { fields }
    StructDecl {
        name: String,
        generics: Vec<String>,
        fields: Vec<FieldDecl>,
        loc: Loc,
    },
    /// class Name<T> extends Base { fields + methods }
    ClassDecl {
        name: String,
        generics: Vec<String>,
        base: Option<String>,
        fields: Vec<FieldDecl>,
        methods: Vec<MethodDecl>,
        loc: Loc,
    },
}

/// The root of the parsed program.
#[derive(Debug, Clone)]
pub struct Program {
    pub items: Vec<Item>,
}
