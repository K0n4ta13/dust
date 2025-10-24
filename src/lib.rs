mod ast;
mod cursor;
mod parser;
mod semantic;
mod token;
mod ui;

use cursor::Cursor;
pub use parser::Parser;
pub use semantic::{SymbolTable, semantic};
pub use token::{Token, TokenKind};
pub use ui::Ui;

use crate::cursor::LexerError;

pub fn tokenize(source: &str) -> impl Iterator<Item = Result<Token, LexerError>> {
    let mut cursor = Cursor::new(source);
    std::iter::from_fn(move || match cursor.advance_token() {
        Ok(token) if token.kind == TokenKind::Eof => None,
        Ok(token) => Some(Ok(token)),
        Err(err) => Some(Err(err)),
    })
}
