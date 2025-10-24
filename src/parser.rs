use std::vec::IntoIter;

use thiserror::Error;

use super::{
    ast::{BinaryOp, Binding, Expr, Stmt, Type, UnaryOp},
    token::{Token, TokenKind},
};

pub struct Parser {
    tokens: IntoIter<Token>,
}

#[derive(Error, Debug)]
pub enum ParseErrorKind {
    #[error("missing open delimiter {0}")]
    MissingOpenDelimiter(char),
    #[error("missing closing delimiter {0}")]
    MissingClosingDelimiter(char),
    #[error("expected {0}, found `{1}`")]
    ExpectedTokenError(TokenKind, TokenKind),
    #[error("expected identifier, found `{0}`")]
    ExpectedIdentError(TokenKind),
    #[error("expected type anotation, found `{0}`")]
    MissingTypeAnotationError(TokenKind),
    #[error("unexpected token {0} found")]
    UnexpectedTokenError(TokenKind),
}

#[derive(Error, Debug)]
#[error("{kind} at line {line}, column {column} ")]
pub struct ParseError {
    pub kind: ParseErrorKind,
    pub line: usize,
    pub column: usize,
}

impl ParseError {
    pub fn new(kind: ParseErrorKind, line: usize, column: usize) -> Self {
        Self { kind, line, column }
    }
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Parser {
        Parser {
            tokens: tokens.into_iter(),
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.consume(TokenKind::Fn)?;
        self.consume(TokenKind::Identifier("main".to_string()))?;
        self.consume(TokenKind::LeftParen)?;
        self.consume(TokenKind::RightParen)?;
        self.consume(TokenKind::LeftBrace)?;
        let body = self.parse_stmt_list()?;
        self.consume(TokenKind::RightBrace)?;
        Ok(body)
    }

    fn parse_stmt_list(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut stmts = Vec::new();
        while !self.check(TokenKind::RightBrace) && !self.check(TokenKind::Eof) {
            let stmt = self.parse_stmt()?;
            stmts.push(stmt);
        }
        Ok(stmts)
    }

    pub fn parse_stmt(&mut self) -> Result<Stmt, ParseError> {
        match self.advance() {
            Token {
                kind: TokenKind::Let,
                ..
            } => self.parse_var_decl(),
            Token {
                kind: TokenKind::Identifier(name),
                ..
            } => self.parse_assignment(name),
            Token {
                kind: TokenKind::If,
                ..
            } => self.parse_if_stmt(),
            Token {
                kind: TokenKind::Print,
                ..
            } => self.parse_print_stmt(),
            Token { kind, span } => Err(ParseError::new(
                ParseErrorKind::UnexpectedTokenError(kind),
                span.line,
                span.column,
            )),
        }
    }

    fn parse_var_decl(&mut self) -> Result<Stmt, ParseError> {
        let name = self.consume_ident()?;
        match self.advance() {
            Token {
                kind: TokenKind::Equal,
                ..
            } => {
                let expr = self.parse_expr_bp(0)?;
                let r#type = expr.hint_type();
                self.consume(TokenKind::Semicolon)?;

                Ok(Stmt::Binding(Binding::Full { name, r#type, expr }))
            }
            Token {
                kind: TokenKind::Colon,
                ..
            } => {
                let r#type = self.consume_type()?;
                match self.consume_if(TokenKind::Semicolon) {
                    true => Ok(Stmt::Binding(Binding::Semi { name, r#type })),
                    false => {
                        let r#type = Some(r#type);
                        self.consume(TokenKind::Equal)?;
                        let expr = self.parse_expr_bp(0)?;
                        self.consume(TokenKind::Semicolon)?;

                        Ok(Stmt::Binding(Binding::Full { name, r#type, expr }))
                    }
                }
            }
            Token { kind, span } => Err(ParseError::new(
                ParseErrorKind::UnexpectedTokenError(kind),
                span.line,
                span.column,
            )),
        }
    }

    fn parse_assignment(&mut self, name: String) -> Result<Stmt, ParseError> {
        self.consume(TokenKind::Equal)?;
        let rhs = self.parse_expr_bp(0)?;
        self.consume(TokenKind::Semicolon)?;

        Ok(Stmt::Assignment { name, rhs })
    }

    fn parse_if_stmt(&mut self) -> Result<Stmt, ParseError> {
        let condition = self.parse_expr_bp(0)?;

        self.consume(TokenKind::LeftBrace)?;
        let body = self.parse_stmt_list()?;
        self.consume(TokenKind::RightBrace)?;

        Ok(Stmt::If { condition, body })
    }

    fn parse_print_stmt(&mut self) -> Result<Stmt, ParseError> {
        self.consume(TokenKind::LeftParen)?;

        let text = match self.advance() {
            Token {
                kind: TokenKind::StrLit(text),
                ..
            } => text,
            Token { kind, span } => {
                return Err(ParseError::new(
                    ParseErrorKind::UnexpectedTokenError(kind),
                    span.line,
                    span.column,
                ));
            }
        };

        self.consume(TokenKind::RightParen)?;
        self.consume(TokenKind::Semicolon)?;

        Ok(Stmt::Print(text))
    }

    fn parse_expr_bp(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let mut lhs = match self.advance() {
            Token {
                kind: TokenKind::IntLit(n),
                ..
            } => Expr::Int(n),
            Token {
                kind: TokenKind::FloatLit(n),
                ..
            } => Expr::Float(n),
            Token {
                kind: TokenKind::Identifier(name),
                ..
            } => Expr::Identifier(name),
            Token {
                kind: TokenKind::StrLit(text),
                ..
            } => Expr::Str(text),
            Token {
                kind: TokenKind::True,
                ..
            } => Expr::True,
            Token {
                kind: TokenKind::False,
                ..
            } => Expr::False,
            Token {
                kind: TokenKind::LeftParen,
                ..
            } => {
                let expr = self.parse_expr_bp(0)?;
                self.consume(TokenKind::RightParen)?;
                expr
            }
            Token {
                kind: TokenKind::Input,
                ..
            } => {
                self.consume(TokenKind::LeftParen)?;

                let text = match self.advance() {
                    Token {
                        kind: TokenKind::StrLit(text),
                        ..
                    } => text,
                    Token { kind, span } => {
                        return Err(ParseError::new(
                            ParseErrorKind::UnexpectedTokenError(kind),
                            span.line,
                            span.column,
                        ));
                    }
                };

                self.consume(TokenKind::RightParen)?;
                Expr::Input(text)
            }
            Token { kind, span } => {
                if let Some(((), r_bp, uop)) = self.prefix_binding_power(&kind) {
                    let rhs = self.parse_expr_bp(r_bp)?;
                    Expr::UnaryOp {
                        unary_op: uop,
                        rhs: Box::new(rhs),
                    }
                } else {
                    return Err(ParseError::new(
                        ParseErrorKind::UnexpectedTokenError(kind),
                        span.line,
                        span.column,
                    ));
                }
            }
        };

        while let Some(op_token) = self.first().map(|t| t.kind) {
            if let Some((l_bp, r_bp, bop)) = self.infix_binding_power(&op_token) {
                if l_bp < min_bp {
                    break;
                }

                self.advance(); // consume op
                let rhs = self.parse_expr_bp(r_bp)?;

                lhs = Expr::BinaryOp {
                    lhs: Box::new(lhs),
                    binary_op: bop,
                    rhs: Box::new(rhs),
                };
                continue;
            }

            break;
        }
        Ok(lhs)
    }

    fn prefix_binding_power(&self, tok: &TokenKind) -> Option<((), u8, UnaryOp)> {
        match tok {
            TokenKind::Plus => Some(((), 11, UnaryOp::Plus)),
            TokenKind::Minus => Some(((), 11, UnaryOp::Minus)),
            _ => None,
        }
    }

    fn infix_binding_power(&self, tok: &TokenKind) -> Option<(u8, u8, BinaryOp)> {
        match tok {
            TokenKind::Plus => Some((7, 8, BinaryOp::Plus)),
            TokenKind::Minus => Some((7, 8, BinaryOp::Minus)),
            TokenKind::Star => Some((9, 10, BinaryOp::Star)),
            TokenKind::Slash => Some((9, 10, BinaryOp::Slash)),
            TokenKind::EqualEqual => Some((3, 4, BinaryOp::EqualEqual)),
            TokenKind::BangEqual => Some((3, 4, BinaryOp::BangEqual)),
            TokenKind::GreaterThan => Some((5, 6, BinaryOp::GreaterThan)),
            TokenKind::LessThan => Some((5, 6, BinaryOp::LessThan)),
            TokenKind::GreaterEqualThan => Some((5, 6, BinaryOp::GreaterEqualThan)),
            TokenKind::LessEqualThan => Some((5, 6, BinaryOp::LessEqualThan)),
            _ => None,
        }
    }

    fn advance(&mut self) -> Token {
        self.tokens.next().unwrap_or(Token::eof())
    }

    fn check(&mut self, kind: TokenKind) -> bool {
        if let Some(token) = self.first() {
            return token.kind == kind;
        }

        false
    }

    fn first(&mut self) -> Option<Token> {
        self.tokens.clone().next()
    }

    fn consume(&mut self, expected_kind: TokenKind) -> Result<(), ParseError> {
        match self.advance() {
            Token { kind, .. } if kind == expected_kind => Ok(()),
            Token {
                kind: TokenKind::LeftParen,
                span,
            } => Err(ParseError::new(
                ParseErrorKind::MissingOpenDelimiter('('),
                span.line,
                span.column,
            )),
            Token {
                kind: TokenKind::RightParen,
                span,
            } => Err(ParseError::new(
                ParseErrorKind::MissingClosingDelimiter(')'),
                span.line,
                span.column,
            )),
            Token {
                kind: TokenKind::LeftBrace,
                span,
            } => Err(ParseError::new(
                ParseErrorKind::MissingOpenDelimiter('{'),
                span.line,
                span.column,
            )),
            Token {
                kind: TokenKind::RightBrace,
                span,
            } => Err(ParseError::new(
                ParseErrorKind::MissingClosingDelimiter('}'),
                span.line,
                span.column,
            )),
            Token { kind, span } => Err(ParseError::new(
                ParseErrorKind::ExpectedTokenError(expected_kind, kind),
                span.line,
                span.column,
            )),
        }
    }

    fn consume_if(&mut self, kind: TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn consume_ident(&mut self) -> Result<String, ParseError> {
        match self.advance() {
            Token {
                kind: TokenKind::Identifier(name),
                ..
            } => Ok(name),
            Token { kind, span } => Err(ParseError::new(
                ParseErrorKind::ExpectedIdentError(kind),
                span.line,
                span.column,
            )),
        }
    }

    fn consume_type(&mut self) -> Result<Type, ParseError> {
        match self.advance() {
            Token {
                kind: TokenKind::Bool,
                ..
            } => Ok(Type::Bool),
            Token {
                kind: TokenKind::Int,
                ..
            } => Ok(Type::Int),
            Token {
                kind: TokenKind::Float,
                ..
            } => Ok(Type::Float),
            Token {
                kind: TokenKind::Str,
                ..
            } => Ok(Type::Str),
            Token { kind, span } => Err(ParseError::new(
                ParseErrorKind::MissingTypeAnotationError(kind),
                span.line,
                span.column,
            )),
        }
    }
}
