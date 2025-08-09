#![allow(unused)]

use std::collections::HashMap;
use std::fmt::Display;
use std::sync::LazyLock;

pub static KEYWORDS: LazyLock<HashMap<String, TokenKind>> = LazyLock::new(||{
    HashMap::from([
        ("let".into(), TokenKind::LetKeyword),
        ("fn".into(), TokenKind::FnKeyword),
    ])
});

#[derive(Debug, PartialEq, Clone)]
pub enum TokenKind {

    // Identifiers
    Ident,

    // Literals
    LiteralInt(i64),

    // operators
    OpAssign,
    OpPlus,
    OpMinus,
    OpMul,
    OpDiv,

    // Keyword(String), // let, fun ...
    LetKeyword,
    FnKeyword,


    // Separators/Punctuators
    DelComma,
    DelSemicolon,
    DelLparen,
    DelRparen,
    DelLbrace,
    DelRbrace,

    LineBreak,
    Illegal,
    EOF, // NUL Token
}

#[derive(PartialEq, Debug)]
pub struct Literal {
    // pointer to begining of token
    pub position: usize,

    // size of token
    pub size: usize
}

impl Literal {
    pub fn new(position: usize, size: usize) -> Self {
        Self {position, size}
    }
}

#[derive(PartialEq, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub literal: Literal
}

impl Token {
    pub fn new(kind: TokenKind, position: usize, size: usize) -> Self {
        Self{kind, literal: Literal{position, size}}
    }
}
