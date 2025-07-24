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
                0 as char // EOF (nothing more to read)
            };
        Ok(())
    }

    fn get_literal(&self, position: usize, size: usize) -> &'a str {
        self.input.get(position..position+size).unwrap()
    }

    fn next_token(&mut self) -> Result<Token> {


        // parse token from char
        let position = self.position;
        let token = match dbg!(self.ch) {
            // delimiters
            ',' => Token{
                kind: TokenKind::DelComma,
                position,
                size:1,
            },
            ';' => Token{
                kind: TokenKind::DelSemicolon,
                position,
                size:1,
            },
            '(' => Token{
                kind: TokenKind::DelLparen,
                position,
                size: 1,
            },
            ')' => Token{
                kind: TokenKind::DelRparen,
                position,
                size: 1,
            },
            '{' => Token{
                kind: TokenKind::DelLbrace,
                position,
                size: 1,
            },
            '}' => Token{
                kind: TokenKind::DelRbrace,
                position,
                size: 1,
            },

            // operators
            '+' => Token{
                kind: TokenKind::OpPlus,
                position,
                size: 1,
            },
            '-' => Token{
                kind: TokenKind::OpMinus,
                position,
                size: 1,
            },
            '*' => Token{
                kind: TokenKind::OpMul,
                position,
                size: 1,
            },
            '/' => Token{
                kind: TokenKind::OpDiv,
                position,
                size: 1,
            },
            '=' => Token{
                kind: TokenKind::OpAssign,
                position,
                size: 1,
            },
            '\0' => Token{
                kind: TokenKind::EOF,
                position,
                size: 0,
            },
            _ => Token{
                kind: TokenKind::Forbidden,
                position,
                size: 0
            }
        };

        // TODO: skip whitespace until reaching first char
        self.read_char()?;
        assert!(self.position>0, "wrong lexer cursor position");

        Ok(token)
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
        let tests: Vec<(Token, &str)> = vec![
            (Token { kind: TokenKind::OpAssign, position: 0, size: 1 }, "="),
            (Token { kind: TokenKind::OpPlus, position: 1, size: 1 }, "+"),
            (Token { kind: TokenKind::DelLparen, position: 2, size: 1 }, "("),
            (Token { kind: TokenKind::DelRparen, position: 3, size: 1 }, ")"),
            (Token { kind: TokenKind::DelLbrace, position: 4, size: 1 }, "{"),
            (Token { kind: TokenKind::DelRbrace, position: 5, size: 1 }, "}"),
            (Token { kind: TokenKind::DelComma, position: 6, size: 1 }, ","),
            (Token { kind: TokenKind::DelSemicolon, position: 7, size: 1 }, ";"),
            (Token { kind: TokenKind::EOF, position: 7, size: 0 }, ""),
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            eprintln!("{}", tok.position);
            let literal = lexer.get_literal(tok.position,tok.size);
            assert_eq!(tok.kind, test.0.kind);
            assert_eq!(tok.position, test.0.position);
            assert_eq!(literal, test.1);
        }
    }

    // #[test]
    // fn next_token_2(){
    //     let input = indoc!{"
    //
    //     let five = 5;
    //     let ten = 10;
    //     
    //     let add = fn(x, y) {
    //         x + y;
    //     }
    //     
    //     let result = add(five, ten);
    //
    //     "};
    //
    //     let mut lexer = Lexer::new(input);
    //     // let tests: Vec<TokenKind> = vec![
    //     //     TokenKind::LET
    //     // ]
    // }

    #[test]
    fn read_char() {
        let input = "hello";
        let mut lex = Lexer::new(input);
        println!("char: {}", lex.ch);
        assert_eq!(lex.ch, 'h');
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
