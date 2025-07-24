#![allow(dead_code)]




use crate::token::{Token, TokenKind};

type Result<T> = std::result::Result<T, String>;

fn add(a: i32, b: i32) -> i32 {
    a+b
}

pub struct Lexer<'a> {
    input: &'a str,
    position: usize, // current position in input (points to current char)
    line: usize,
    ch: char // current char under examination
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Lexer<'a> {
        Lexer{
            input,
            position: 0,
            line: 0,
            ch: input.chars().next().expect("cannot create lexer from empty input")
        }
    }

    fn char_ahead(&self) -> bool {
        self.input.chars()
            .skip(self.position + 1)
            .peekable()
            .peek()
            .is_some()
    }

    // look ahead and read one char
    // cursor to the current char being read
    fn read_char(&mut self) -> Result<()> {
        self.ch = if self.char_ahead() {
            self.position += 1;
            self.input.chars().nth(self.position)
                .ok_or(format!("reading next char at pos: {}", self.position))?
        } else {
                0 as char // EOF (nothing more to read)
            };
        Ok(())
    }

    fn swallow_space(&mut self) {

        // we are already at EOF
        if self.ch == '\0'{
            return;
        }
        if let Some((idx, ch)) = self.input.get(self.position..)
            .unwrap().chars().enumerate().find(|(_, c)| !(c.is_whitespace() && *c != '\n')){
            self.ch = ch;
            self.position += idx;
        } else {
            // we reached EOF
            self.ch = '\0';
        }
    }


    pub fn get_literal(&self, position: usize, size: usize) -> &'a str {
        self.input.get(position..position+size).unwrap()
    }

    pub fn next_token(&mut self) -> Result<Token> {

        // swallow space and advance cursor
        self.swallow_space();
        dbg!(self.ch);
        dbg!(self.position);

        // parse token from char
        let position = self.position;

        let token = match self.ch {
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
            '\n' => {
                self.line +=1 ;
                Token{
                    kind: TokenKind::LineBreak,
                    position,
                    size:1
                }
            },
            '\0' => Token{
                kind: TokenKind::EOF,
                position,
                size: 0,
            },
            _ => Token{
                kind: TokenKind::Unknown,
                position,
                size: 1
            }
        };

        // if let TokenKind::Forbidden = token.kind {
        //     return Err(format!(
        //         "forbidden token `{}' at col:{} `{}'",
        //         self.ch,
        //         token.position,
        //         self.input.get(token.position..).unwrap()
        //     ))
        // }

        // read next char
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

    #[test]
    fn next_token_skip_space() {
        let input = "  =+()  {},; ";
        let tests: Vec<(Token                  , &str)> = vec![
            (Token { kind: TokenKind::OpAssign     , position: 2    , size: 1 } , "=") ,
            (Token { kind: TokenKind::OpPlus       , position: 3    , size: 1 } , "+") ,
            (Token { kind: TokenKind::DelLparen    , position: 4    , size: 1 } , "(") ,
            (Token { kind: TokenKind::DelRparen    , position: 5    , size: 1 } , ")") ,
            (Token { kind: TokenKind::DelLbrace    , position: 8    , size: 1 } , "{") ,
            (Token { kind: TokenKind::DelRbrace    , position: 9    , size: 1 } , "}") ,
            (Token { kind: TokenKind::DelComma     , position: 10    , size: 1 } , ",") ,
            (Token { kind: TokenKind::DelSemicolon , position: 11    , size: 1 } , ";") ,
            (Token { kind: TokenKind::EOF          , position: 12    , size: 0 } , "")  ,
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            let literal = lexer.get_literal(tok.position,tok.size);
            // dbg!(literal);
            // dbg!(test.1);
            assert_eq!(tok.kind, test.0.kind);
            assert_eq!(tok.position, test.0.position);
            assert_eq!(literal, test.1);
        }
    }


    #[test]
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
        lexer.next_token().unwrap();
        let tok = lexer.next_token().unwrap();
        dbg!(tok);
        todo!("book p17")
        // let tests: Vec<TokenKind> = vec![
        //     TokenKind::LET
        // ]
    }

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
