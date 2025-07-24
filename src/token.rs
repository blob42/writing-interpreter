#![allow(unused)]

use std::fmt::Display;


#[derive(Debug, PartialEq)]
pub enum TokenKind {

    // identifiers + literals
    // Identifier(String), //add, foobar, x, y ...
    // Integer(i32), // 123455

    // operators
    OpAssign,
    OpPlus,
    OpMinus,
    OpMul,
    OpDiv,

    // Keyword(String), // let, fun ...

    DelComma,
    DelSemicolon,
    DelLparen,
    DelRparen,
    DelLbrace,
    DelRbrace,

    LineBreak,
    Unknown,
    EOF, // NUL Token
}

#[derive(PartialEq, Debug)]
pub struct Token {
    pub kind: TokenKind,


    // pointer to begining of token
    pub position: usize,

    // size of token
    pub size: usize
}
