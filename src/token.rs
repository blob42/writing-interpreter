#![allow(unused)]

use std::fmt::Display;

pub mod delimiters {
    use std::{fmt::Display};

    #[derive(Debug, PartialEq)]
    pub enum Delimiter {
        Comma,
        Semicolon,
        Lparen,
        Rparen,
        Lbrace,
        Rbrace,
    }


    impl Display for Delimiter {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Delimiter::Comma => write!(f, ","),
                Delimiter::Semicolon => write!(f, ";"),
                Delimiter::Lparen => write!(f, "("),
                Delimiter::Rparen => write!(f, ")"),
                Delimiter::Lbrace => write!(f, "{{"),
                Delimiter::Rbrace => write!(f, "}}"),
            }
        }
    }


    pub const COMMA: Delimiter = Delimiter::Comma;
    pub const SEMICOLON: Delimiter = Delimiter::Semicolon;
    pub const LPAREN: Delimiter = Delimiter::Lparen;
    pub const RPAREN: Delimiter = Delimiter::Rparen;
    pub const LBRACE: Delimiter = Delimiter::Lbrace;
    pub const RBRACE: Delimiter = Delimiter::Rbrace;
}


pub mod operators {
    use std::fmt::Display;


    #[derive(Debug, PartialEq)]
    pub enum Operator {
        Assign,
        Plus,
        Minus,
        Mul,
        Div
    }

    impl Display for Operator {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                Operator::Assign => write!(f, "="),
                Operator::Plus => write!(f, "+"),
                Operator::Minus => write!(f, "-"),
                Operator::Mul => write!(f, "*"),
                Operator::Div => write!(f, "/"),
            }

        }
    }

    pub const ASSIGN:  Operator = Operator::Assign;
    pub const PLUS:  Operator = Operator::Plus;
    pub const MIN:  Operator = Operator::Minus;
    pub const DIV:  Operator = Operator::Mul;
    pub const MUL: Operator = Operator::Div;

}

#[derive(Debug, PartialEq)]
pub enum Token {

    // identifiers + literals
    Identifier(String), //add, foobar, x, y ...
    Integer(i32), // 123455

    Operator(operators::Operator), // = + - / ...

    Keyword(String), // let, fun ...

    Delimiters(delimiters::Delimiter), // ,;(){}
}


impl Display for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Identifier(i) => write!(f, "Identifier({})", i),
            Token::Integer(i) => write!(f, "Integer({})", i),
            Token::Operator(o) => write!(f, "Operator({})", o),
            Token::Keyword(k) => write!(f, "Keyword({})", k),
            Token::Delimiters(d) => write!(f, "Delimiter({})", d),
        }
    }
}

impl TryFrom<char> for Token {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            // delimiters
            ',' => Ok(Token::Delimiters(delimiters::COMMA)),
            ';' => Ok(Token::Delimiters(delimiters::SEMICOLON)),
            '(' => Ok(Token::Delimiters(delimiters::LPAREN)),
            ')' => Ok(Token::Delimiters(delimiters::RPAREN)),
            '{' => Ok(Token::Delimiters(delimiters::LBRACE)),
            '}' => Ok(Token::Delimiters(delimiters::RBRACE)),

            // operators
            '+' => Ok(Token::Operator(operators::PLUS)),
            '-' => Ok(Token::Operator(operators::MIN)),
            '*' => Ok(Token::Operator(operators::MUL)),
            '/' => Ok(Token::Operator(operators::DIV)),
            '=' => Ok(Token::Operator(operators::ASSIGN)),
            _ => Err(format!("not a delimiter `{}'", c))
        }
    }
}
