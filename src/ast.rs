#[derive(Debug, PartialEq, Clone)]
pub enum Stmt {
    Binding(Binding),
    Assignment { name: String, rhs: Expr },
    If { condition: Expr, body: Vec<Stmt> },
    Print(String),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Binding {
    Full {
        name: String,
        r#type: Option<Type>,
        expr: Expr,
    },
    Semi {
        name: String,
        r#type: Type,
    },
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Type {
    Bool,
    Str,
    Int,
    Float,
    Unknown,
}

impl std::fmt::Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Bool => write!(f, "bool"),
            Type::Str => write!(f, "str"),
            Type::Int => write!(f, "int"),
            Type::Float => write!(f, "float"),
            Type::Unknown => write!(f, "unknown"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expr {
    Int(i32),
    Float(f64),
    Identifier(String),
    Str(String),
    True,
    False,
    UnaryOp {
        unary_op: UnaryOp,
        rhs: Box<Expr>,
    },
    BinaryOp {
        lhs: Box<Expr>,
        binary_op: BinaryOp,
        rhs: Box<Expr>,
    },
    Input(String),
}

impl Expr {
    pub(crate) fn hint_type(&self) -> Option<Type> {
        match self {
            Expr::Int(_) => Some(Type::Int),
            Expr::Float(_) => Some(Type::Float),
            Expr::Str(_) => Some(Type::Str),
            Expr::True => Some(Type::Bool),
            Expr::False => Some(Type::Bool),
            Expr::UnaryOp { rhs, .. } => rhs.hint_type(),
            Expr::BinaryOp { lhs, .. } => lhs.hint_type(),
            _ => None,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum UnaryOp {
    Plus,
    Minus,
    Bang,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum BinaryOp {
    Plus,
    Minus,
    Star,
    Slash,
    EqualEqual,
    BangEqual,
    LessThan,
    LessEqualThan,
    GreaterThan,
    GreaterEqualThan,
}

impl std::fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Plus => write!(f, "+"),
            UnaryOp::Minus => write!(f, "-"),
            UnaryOp::Bang => write!(f, "!"),
        }
    }
}

impl std::fmt::Display for BinaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinaryOp::Plus => write!(f, "+"),
            BinaryOp::Minus => write!(f, "-"),
            BinaryOp::Star => write!(f, "*"),
            BinaryOp::Slash => write!(f, "/"),
            BinaryOp::EqualEqual => write!(f, "=="),
            BinaryOp::BangEqual => write!(f, "!="),
            BinaryOp::LessThan => write!(f, "<"),
            BinaryOp::LessEqualThan => write!(f, "<="),
            BinaryOp::GreaterThan => write!(f, ">"),
            BinaryOp::GreaterEqualThan => write!(f, ">="),
        }
    }
}
