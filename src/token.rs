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

    Forbidden,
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


// impl Display for TokenKind {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             TokenKind::Identifier(i) => write!(f, "Identifier({})", i),
//             TokenKind::Integer(i) => write!(f, "Integer({})", i),
//             TokenKind::Operator(o) => write!(f, "Operator({})", o),
//             TokenKind::Keyword(k) => write!(f, "Keyword({})", k),
//             TokenKind::Delimiters(d) => write!(f, "Delimiter({})", d),
//         }
//     }
// }

impl TryFrom<char> for TokenKind {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            // delimiters
            ',' => Ok(TokenKind::DelComma),
            ';' => Ok(TokenKind::DelSemicolon),
            '(' => Ok(TokenKind::DelLparen),
            ')' => Ok(TokenKind::DelRparen),
            '{' => Ok(TokenKind::DelLbrace),
            '}' => Ok(TokenKind::DelRbrace),

            // // operators
            '+' => Ok(TokenKind::OpPlus),
            '-' => Ok(TokenKind::OpMinus),
            '*' => Ok(TokenKind::OpMul),
            '/' => Ok(TokenKind::OpDiv),
            '=' => Ok(TokenKind::OpAssign),
            _ => Err(format!("no token from char `{}'", c))
        }
    }
}
