/// The resolved semantic type system for Lexin.
#[derive(Debug, Clone, PartialEq)]
pub enum Ty {
    Int,
    Float,
    Bool,
    Char,
    Str,
    Void,
    Null,
    Ptr(Box<Ty>),
    Array(Box<Ty>),
    /// A named struct or class, with monomorphized type arguments.
    Named(String, Vec<Ty>),
    /// A closure / function pointer.
    Fn(Vec<Ty>, Box<Ty>),
    /// An unresolved generic type parameter (e.g. T).
    Generic(String),
    /// Type of an error recovery node.
    Error,
}

impl Ty {
    /// Emit the C representation of this type (without trailing space).
    pub fn to_c(&self) -> String {
        match self {
            Ty::Int        => "int".to_string(),
            Ty::Float      => "double".to_string(),
            Ty::Bool       => "int".to_string(),  // C uses int for bool
            Ty::Char       => "char".to_string(),
            Ty::Str        => "LxStr".to_string(),
            Ty::Void       => "void".to_string(),
            Ty::Null       => "void*".to_string(),
            Ty::Ptr(inner) => format!("{}*", inner.to_c()),
            Ty::Array(elem)=> format!("{}*", elem.to_c()),
            Ty::Named(n, args) if args.is_empty() => n.clone(),
            Ty::Named(n, args) => {
                let arg_str = args.iter().map(|a| a.to_c()).collect::<Vec<_>>().join("_");
                format!("{}__{}", n, arg_str)
            }
            Ty::Fn(_, _)   => "LxClosure".to_string(),
            Ty::Generic(s) => s.clone(),
            Ty::Error      => "/* error */".to_string(),
        }
    }

    pub fn is_numeric(&self) -> bool {
        matches!(self, Ty::Int | Ty::Float | Ty::Char)
    }

    pub fn is_error(&self) -> bool {
        matches!(self, Ty::Error)
    }
}

impl std::fmt::Display for Ty {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_c())
    }
}
