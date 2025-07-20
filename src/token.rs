#![allow(unused)]

use std::fmt::Display;


#[derive(Debug, PartialEq)]
pub enum TokenKind {

    // identifiers + literals
    Identifier(String), //add, foobar, x, y ...
    Integer(i32), // 123455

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

    EOF, // NUL
}

#[derive(PartialEq, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub literal: String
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

impl TryFrom<char> for Token {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            // delimiters
            ',' => Ok(TokenKind::Delimiters(delimiters::COMMA)),
            ';' => Ok(TokenKind::Delimiters(delimiters::SEMICOLON)),
            '(' => Ok(TokenKind::Delimiters(delimiters::LPAREN)),
            ')' => Ok(TokenKind::Delimiters(delimiters::RPAREN)),
            '{' => Ok(TokenKind::Delimiters(delimiters::LBRACE)),
            '}' => Ok(TokenKind::Delimiters(delimiters::RBRACE)),

            // operators
            '+' => Ok(TokenKind::Operator(operators::PLUS)),
            '-' => Ok(TokenKind::Operator(operators::MIN)),
            '*' => Ok(TokenKind::Operator(operators::MUL)),
            '/' => Ok(TokenKind::Operator(operators::DIV)),
            '=' => Ok(TokenKind::Operator(operators::ASSIGN)),
            _ => Err(format!("not a delimiter `{}'", c))
        }
    }
}
