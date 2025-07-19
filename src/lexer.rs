#![allow(dead_code)]


use crate::token::Token;

type Result<T> = std::result::Result<T, &'static str>;

fn add(a: i32, b: i32) -> i32 {
    a+b
}

struct Lexer {
    input: String,
    position: i32, // current position in input (points to current char)
    read_position: i32, // current reading position in input (after current char)
    ch: char // current char under examination
}

impl Lexer {
    fn new(input: String) -> Lexer {
        //TODO!:
        Lexer{input, position: 0, read_position: 0, ch: 'a'}
    }


    fn next_token(&self) -> Result<Token> {
        Ok(Token::Integer(4))
    }
}

#[cfg(test)]
mod tests {
    use crate::token::{delimiters::*, operators::*, Token};

    use super::*;
    use rstest::*;

    type Result<T> = std::result::Result<T, &'static str>;

    #[rstest]
    #[case((1,2), 3)]
    fn it_works(#[case] input: (i32, i32), #[case] expected: i32) {
        assert_eq!(expected, add(input.0, input.1));
    }


    // test next_token
    #[test]
    fn next_token() {
        let input = "=+(){},;";
        let tests: Vec<Token> = vec![
            Token::Operator(ASSIGN),
            Token::Operator(PLUS),
            Token::Delimiters(LPAREN),
            Token::Delimiters(RPAREN),
            Token::Delimiters(LBRACE),
            Token::Delimiters(RBRACE),
            Token::Delimiters(COMMA),
            Token::Delimiters(SEMICOLON),
        ];

        let lex = Lexer::new(input.into());

        for test in tests {
            let tok = lex.next_token().unwrap();
            assert_eq!(tok, test);
        }
    }
}
