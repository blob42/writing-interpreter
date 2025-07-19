#![allow(unused)]

use std::fmt::Display;

pub mod delimiters {
    use std::fmt::Display;

    #[derive(Debug, Clone)]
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


    #[derive(Debug, Clone)]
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

#[derive(Debug)]
pub enum Token {

    // identifiers + literals
    Identifier(String), //add, foobar, x, y ...
    Integer(i32), // 123455

    Operator(operators::Operator), // = + - / ...

    Keyword(String), // let, fun ...

    Delimiters(delimiters::Delimiter), // ,;(){}
}

impl PartialEq for Token {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Identifier(l0), Self::Identifier(r0)) => l0 == r0,
            (Self::Integer(l0), Self::Integer(r0)) => l0 == r0,
            (Self::Operator(l0), Self::Operator(r0)) => l0.to_string() == r0.to_string(),
            (Self::Keyword(l0), Self::Keyword(r0)) => l0 == r0,
            (Self::Delimiters(l0), Self::Delimiters(r0)) => l0.to_string() == r0.to_string(),
            _ => false,
        }
    }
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
