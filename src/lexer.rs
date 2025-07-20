#![allow(dead_code)]




use crate::token::{Token, TokenKind};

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
            self.input.chars().nth(self.position).ok_or(format!("reading next char at pos: {}", self.position))?
        } else {
                0 as char // NUL (nothing more to read)
            };
        Ok(())
    }

    fn next_token(&mut self) -> Result<Token> {

        // self.read_char()?;
        Err("lol".into())
        // Ok(Token::Integer(4))
    }
}

#[cfg(test)]
mod tests {
    use crate::token::{TokenKind};
    use indoc::indoc;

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
    fn next_token_base() {
        let input = "=+(){},;";
        let tests: Vec<TokenKind> = vec![
            TokenKind::OpAssign,
            TokenKind::OpPlus,
            TokenKind::DelLparen,
            TokenKind::DelRparen,
            TokenKind::DelLbrace,
            TokenKind::DelRbrace,
            TokenKind::DelComma,
            TokenKind::DelSemicolon,
            TokenKind::EOF,
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            assert_eq!(tok.kind, test);
        }
    }

    // #[test]
    fn next_token_2(){
        let input = indoc!{"

        let five = 5;
        let ten = 10;
        
        let add = fn(x, y) {
            x + y;
        }
        
        let result = add(five, ten);

        "};

        let mut lexer = Lexer::new(input);
        // let tests: Vec<TokenKind> = vec![
        //     TokenKind::LET
        // ]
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
