use thiserror::Error;

use crate::token::{Span, TokenKind};

use super::token::{Token, TokenKind::*};
use std::str::CharIndices;

pub(crate) struct Cursor<'a> {
    src: &'a str,
    chars: CharIndices<'a>,
    current: usize,
    line: usize,
    column: usize,
}

#[derive(Error, Debug)]
pub enum LexerErrorKind {
    #[error("unterminated str, expected '\"', found '{0}'")]
    ParseStrError(char),
    #[error("invalid char '{0}' found")]
    InvalidChar(char),
}

#[derive(Error, Debug)]
#[error("{kind} at line {line}, column {column} ")]
pub struct LexerError {
    pub kind: LexerErrorKind,
    pub line: usize,
    pub column: usize,
}

impl LexerError {
    pub fn new(kind: LexerErrorKind, line: usize, column: usize) -> Self {
        Self { kind, line, column }
    }
}

const EOF: char = '\0';

impl<'a> Cursor<'a> {
    pub(crate) fn new(source: &'a str) -> Self {
        Self {
            src: source,
            chars: source.char_indices(),
            current: 0,
            line: 1,
            column: 0,
        }
    }

    pub(crate) fn advance_token(&mut self) -> Result<Token, LexerError> {
        let token = match self.bump() {
            '(' => Token::new(LeftParen, self.span(self.current)),
            ')' => Token::new(RightParen, self.span(self.current)),
            '{' => Token::new(LeftBrace, self.span(self.current)),
            '}' => Token::new(RightBrace, self.span(self.current)),
            '-' => match self.first() {
                '0'..='9' => self.number(true),
                _ => Token::new(Minus, self.span(self.current)),
            },
            '+' => match self.first() {
                '0'..='9' => self.number(true),
                _ => Token::new(Plus, self.span(self.current)),
            },
            ';' => Token::new(Semicolon, self.span(self.current)),
            '*' => Token::new(Star, self.span(self.current)),
            '/' => Token::new(Slash, self.span(self.current)),
            ':' => Token::new(Colon, self.span(self.current)),
            '!' => match self.bump_if('=') {
                true => Token::new(BangEqual, self.span(self.current - 1)),
                false => panic!(),
            },
            '=' => match self.bump_if('=') {
                true => Token::new(EqualEqual, self.span(self.current - 1)),
                false => Token::new(Equal, self.span(self.current)),
            },
            '<' => match self.bump_if('=') {
                true => Token::new(LessEqualThan, self.span(self.current - 1)),
                false => Token::new(LessThan, self.span(self.current)),
            },
            '>' => match self.bump_if('=') {
                true => Token::new(GreaterEqualThan, self.span(self.current - 1)),
                false => Token::new(GreaterThan, self.span(self.current)),
            },
            ' ' | '\r' | '\t' => self.advance_token()?,
            '\n' => {
                self.line += 1;
                self.column = 1;
                self.advance_token()?
            }
            '"' => self.string()?,
            '1'..='9' => self.number(false),
            c if self.is_alpha(c) => self.identifier(),
            EOF => Token::new(Eof, self.span(self.current)),
            c => {
                return Err(LexerError::new(
                    LexerErrorKind::InvalidChar(c),
                    self.line,
                    self.column,
                ));
            }
        };

        Ok(token)
    }

    fn identifier(&mut self) -> Token {
        let start = self.current;

        while matches!(self.first(), 'a'..='z' | 'A'..='Z' | '0'..='9' | '_') {
            self.bump();
        }

        let end = self.current + 1;
        let ident = self.src[start..end].to_string();
        if let Some(kind) = self.keyword(&ident) {
            return Token::new(kind, self.span(start));
        }

        Token::new(Identifier(ident), self.span(start))
    }

    fn number(&mut self, sign: bool) -> Token {
        let start = match sign {
            true => self.current - 1,
            false => self.current,
        };

        while let '0'..='9' = self.first() {
            self.bump();
        }
        if self.first() == '.' {
            self.bump();
            while let '0'..='9' = self.first() {
                self.bump();
            }
            let end = self.current + 1;
            // Safe unwrap: validated as a f64 earlier.
            let number = self.src[start..end].parse::<f64>().unwrap();
            Token::new(FloatLit(number), self.span(start))
        } else {
            let end = self.current + 1;
            // Safe unwrap: validated as a i32 earlier.
            let number = self.src[start..end].parse::<i32>().unwrap();
            Token::new(IntLit(number), self.span(start))
        }
    }

    fn string(&mut self) -> Result<Token, LexerError> {
        let start = self.current;

        while matches!(self.first(), 'a'..='z' | 'A'..='Z' | '0'..='9' | '_' | ' ') {
            self.bump();
        }

        if self.first() != '"' {
            return Err(LexerError::new(
                LexerErrorKind::ParseStrError(self.bump()),
                self.line,
                self.column,
            ));
        }
        self.bump();

        let end = self.current;
        let string = self.src[start + 1..end].to_string();
        Ok(Token::new(StrLit(string), self.span(start)))
    }

    fn keyword(&self, ident: &str) -> Option<TokenKind> {
        match ident {
            "true" => Some(True),
            "false" => Some(False),
            "fn" => Some(Fn),
            "if" => Some(If),
            "print" => Some(Print),
            "input" => Some(Input),
            "let" => Some(Let),
            "bool" => Some(Bool),
            "int" => Some(Int),
            "float" => Some(Float),
            "str" => Some(Str),
            _ => None,
        }
    }

    fn span(&self, start: usize) -> Span {
        Span::new(
            start,
            self.current + 1,
            self.line,
            self.column - (self.current + 1 - start),
        )
    }

    fn is_alpha(&self, c: char) -> bool {
        matches!(c, 'a'..='z' | 'A'..='Z' | '_')
    }

    fn bump(&mut self) -> char {
        match self.chars.next() {
            Some((idx, c)) => {
                self.current = idx;
                self.column += 1;
                c
            }
            None => EOF,
        }
    }

    fn bump_if(&mut self, c: char) -> bool {
        if self.first() == c {
            self.bump();
            return true;
        }

        false
    }

    fn first(&self) -> char {
        self.chars.clone().next().map(|(_, c)| c).unwrap_or(EOF)
    }
}
