#![allow(dead_code)]


use crate::token::Token;

type Result<T> = std::result::Result<T, String>;

fn add(a: i32, b: i32) -> i32 {
    a+b
}

struct Lexer<'a> {
    input: &'a str,
    position: usize, // current position in input (points to current char)
    ch: char // current char under examination
}

impl<'a> Lexer<'a> {
    fn new(input: &'a str) -> Lexer<'a> {
        Lexer{
            input,
            position: 0,
            ch: input.chars().next().expect("cannot create lexer from empty input")
        }
    }

    fn read_char(&mut self) -> Result<()> {
        self.ch = if self.input.chars().skip(self.position + 1).peekable().peek().is_some() {
            self.position += 1;
            dbg!(self.input.chars().nth(self.position).ok_or("reading next char")?)
        } else {
                0 as char // NUL (nothing more to read)
            };
        Ok(())
    }

    fn next_token(&mut self) -> Result<Token> {
        let tok = Token::try_from(self.ch)?;
        self.read_char()?;
        Ok(tok)
        // Ok(Token::Integer(4))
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

        let mut lex = Lexer::new(input);

        for test in tests {
            let tok = lex.next_token().unwrap();
            assert_eq!(tok, test);
        }
    }

    #[test]
    fn read_char() {
        let input = "hello";
        let mut lex = Lexer::new(input);
        println!("char: {}", lex.ch);
        lex.read_char().unwrap();
        assert_eq!(lex.ch, 'e');
        lex.read_char().unwrap();
        assert_eq!(lex.ch, 'l');
        lex.read_char().unwrap();
        assert_eq!(lex.ch, 'l');
        lex.read_char().unwrap();
        assert_eq!(lex.ch, 'o');
        lex.read_char().unwrap();
        assert_eq!(lex.ch, 0 as char);

    }
}
