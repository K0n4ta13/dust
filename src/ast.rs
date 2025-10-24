use crate::SymbolTable;

use super::semantic::SemanticError;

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

#[derive(Debug, PartialEq, Clone)]
pub enum Value {
    Int(i32),
    Float(f64),
    Str(String),
    Bool(bool),
}

impl Expr {
    pub fn expr_type(
        &self,
        expected: Option<Type>,
        symbols_table: &SymbolTable,
    ) -> Result<Type, SemanticError> {
        match self {
            Expr::Int(_) => Ok(Type::Int),
            Expr::Float(_) => Ok(Type::Float),
            Expr::Identifier(name) => symbols_table
                .get_binding(name)
                .map(|b| b.r#type)
                .ok_or(SemanticError::UndeclaredVariable(name.clone())),
            Expr::Str(_) => Ok(Type::Str),
            Expr::True | Expr::False => Ok(Type::Bool),
            Expr::UnaryOp { unary_op, rhs } => {
                let expr_type = rhs.expr_type(expected, symbols_table)?;
                match expr_type {
                    Type::Str => Err(SemanticError::IncompatibleType(
                        expr_type,
                        Op::UnaryOp(*unary_op),
                    )),
                    _ => Ok(expr_type),
                }
            }
            Expr::BinaryOp {
                lhs,
                binary_op,
                rhs,
            } => {
                let (lhs_type, rhs_type) = match (
                    lhs.expr_type(expected, symbols_table)?,
                    rhs.expr_type(expected, symbols_table)?,
                ) {
                    (Type::Unknown, Type::Unknown) => (Type::Unknown, Type::Unknown),
                    (lhs_type, Type::Unknown) => (lhs_type, lhs_type),
                    (Type::Unknown, rhs_type) => (rhs_type, rhs_type),
                    (lhs_type, rhs_type) => (lhs_type, rhs_type),
                };
                let true_type = match lhs_type == rhs_type {
                    true => lhs_type,
                    false => return Err(SemanticError::ExprMismatchType(lhs_type, rhs_type)),
                };
                match (true_type, binary_op.is_relational()) {
                    (Type::Bool | Type::Int | Type::Float, true) => Ok(Type::Bool),
                    (Type::Bool | Type::Int | Type::Float, false) => Ok(true_type),
                    (Type::Str, _) => Err(SemanticError::IncompatibleType(
                        true_type,
                        Op::BinaryOp(*binary_op),
                    )),
                    (Type::Unknown, _) => Ok(Type::Unknown),
                }
            }
            Expr::Input(_) => Ok(expected.unwrap_or(Type::Unknown)),
        }
    }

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

    pub(crate) fn const_eval(&self) -> Option<Value> {
        match self {
            Expr::Int(v) => Some(Value::Int(*v)),
            Expr::Float(v) => Some(Value::Float(*v)),
            Expr::True => Some(Value::Bool(true)),
            Expr::False => Some(Value::Bool(false)),
            Expr::Str(v) => Some(Value::Str(v.clone())),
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

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Op {
    UnaryOp(UnaryOp),
    BinaryOp(BinaryOp),
}

impl std::fmt::Display for Op {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Op::UnaryOp(unary_op) => write!(f, "{unary_op}"),
            Op::BinaryOp(binary_op) => write!(f, "{binary_op}"),
        }
    }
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

impl BinaryOp {
    fn is_relational(&self) -> bool {
        use BinaryOp::*;

        matches!(
            self,
            EqualEqual | BangEqual | LessThan | LessEqualThan | GreaterThan | GreaterEqualThan
        )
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
