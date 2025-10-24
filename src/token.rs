#[derive(Debug, PartialEq, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Default)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

impl Span {
    pub(crate) fn new(start: usize, end: usize, line: usize, column: usize) -> Span {
        Span {
            start,
            end,
            line,
            column,
        }
    }
}

impl Token {
    pub fn new(kind: TokenKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn eof() -> Self {
        Self {
            kind: TokenKind::Eof,
            span: Span::default(),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind {
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    Minus,
    Plus,
    Semicolon,
    Colon,
    Slash,
    Star,
    BangEqual,
    Equal,
    EqualEqual,
    LessThan,
    LessEqualThan,
    GreaterThan,
    GreaterEqualThan,

    Identifier(String),
    StrLit(String),
    IntLit(i32),
    FloatLit(f64),

    True,
    False,
    Bool,
    Int,
    Float,
    Str,
    Fn,
    If,
    Print,
    Input,
    Let,
    Eof,
}

impl std::fmt::Display for TokenKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TokenKind::LeftParen => write!(f, "("),
            TokenKind::RightParen => write!(f, ")"),
            TokenKind::LeftBrace => write!(f, "{{"),
            TokenKind::RightBrace => write!(f, "}}"),
            TokenKind::Minus => write!(f, "-"),
            TokenKind::Plus => write!(f, "+"),
            TokenKind::Semicolon => write!(f, ";"),
            TokenKind::Colon => write!(f, ":"),
            TokenKind::Slash => write!(f, "/"),
            TokenKind::Star => write!(f, "*"),
            TokenKind::BangEqual => write!(f, "!="),
            TokenKind::Equal => write!(f, "="),
            TokenKind::EqualEqual => write!(f, "=="),
            TokenKind::LessThan => write!(f, "<"),
            TokenKind::LessEqualThan => write!(f, "<="),
            TokenKind::GreaterThan => write!(f, ">"),
            TokenKind::GreaterEqualThan => write!(f, ">="),
            TokenKind::Identifier(name) => write!(f, "{}", name),
            TokenKind::StrLit(value) => write!(f, "\"{}\"", value),
            TokenKind::IntLit(value) => write!(f, "{}", value),
            TokenKind::FloatLit(value) => write!(f, "{}", value),
            TokenKind::True => write!(f, "true"),
            TokenKind::False => write!(f, "false"),
            TokenKind::Bool => write!(f, "bool"),
            TokenKind::Int => write!(f, "int"),
            TokenKind::Float => write!(f, "float"),
            TokenKind::Str => write!(f, "str"),
            TokenKind::Fn => write!(f, "fn"),
            TokenKind::If => write!(f, "if"),
            TokenKind::Print => write!(f, "print"),
            TokenKind::Input => write!(f, "input"),
            TokenKind::Let => write!(f, "let"),
            TokenKind::Eof => write!(f, "Eof"),
        }
    }
}
