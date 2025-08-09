#![allow(dead_code)]

use std::error::Error;
use crate::token::{Token, TokenKind, KEYWORDS};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn add(a: i32, b: i32) -> i32 {
    a + b
}

pub struct Lexer<'a> {
    input: &'a str,
    position: usize, // current position in input (points to current char)
    line: usize,
    ch: char, // current char under examination
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Lexer<'a> {
        Lexer {
            input,
            position: 0,
            line: 0,
            ch: input
                .chars()
                .next()
                .expect("cannot create lexer from empty input"),
        }
    }

    fn char_ahead(&self) -> bool {
        self.input
            .chars()
            .skip(self.position + 1)
            .peekable()
            .peek()
            .is_some()
    }

    fn non_space_ahead(&self) -> bool {
        self.input
            .chars()
            .skip(self.position + 1)
            .peekable()
            .peek()
            .is_some_and(|c| c.is_alphanumeric())
    }

    // look ahead and read one char
    // cursor to the current char being read
    fn read_char(&mut self) -> Result<()> {
        self.ch = if self.char_ahead() {
            self.position += 1;
            self.input
                .chars()
                .nth(self.position)
                .ok_or(format!("reading next char at pos: {}", self.position))?
        } else {
            self.position += 1;
            0 as char // EOF (nothing more to read)
        };
        Ok(())
    }

    fn swallow_space(&mut self) {
        // we are already at EOF
        if self.ch == '\0' {
            return;
        }
        if let Some((idx, ch)) = self
            .input
            .get(self.position..)
            .unwrap()
            .chars()
            .enumerate()
            .find(|(_, c)| !(c.is_whitespace() && *c != '\n'))
        {
            self.ch = ch;
            self.position += idx;
        } else {
            // we reached EOF
            self.ch = '\0';
        }
    }

    pub fn get_literal(&self, position: usize, size: usize) -> &'a str {
        self.input.get(position..position + size).unwrap()
    }

    pub fn read_identifier(&mut self) -> Result<Token> {
        let mut ident = String::new();
        while self.non_space_ahead() {
            ident.push(self.ch);
            self.read_char()?;
        }
        ident.push(self.ch);

        let ident_pos = self.position-ident.len()+1;


        let tok = if KEYWORDS.contains_key(&ident){
            let kind = KEYWORDS.get(&ident).unwrap();
            Token::new(
                kind.clone(),
                ident_pos,
                ident.len()
            )
        } else if let Ok(val) = ident.parse::<i64>() {
            Token::new(TokenKind::LiteralInt(val), ident_pos, ident.len())
        } else {
            Token::new(TokenKind::Ident, ident_pos, ident.len())
        };
        Ok(tok)
        
    }

    pub fn next_token(&mut self) -> Result<Token> {
        // swallow space and advance cursor
        self.swallow_space();
        // dbg!(self.ch);
        // dbg!(self.position);

        // parse token from char
        let position = self.position;

        let token = match self.ch {
            // delimiters
            ',' => Token::new(TokenKind::DelComma, position, 1),
            ';' => Token::new(TokenKind::DelSemicolon, position, 1),
            '(' => Token::new(TokenKind::DelLparen, position, 1),
            ')' => Token::new(TokenKind::DelRparen, position, 1),
            '{' => Token::new(TokenKind::DelLbrace, position, 1),
            '}' => Token::new(TokenKind::DelRbrace, position, 1),

            // operators
            '+' => Token::new(TokenKind::OpPlus, position, 1),
            '-' => Token::new(TokenKind::OpMinus, position, 1),
            '*' => Token::new(TokenKind::OpMul, position, 1),
            '/' => Token::new(TokenKind::OpDiv, position, 1),
            '=' => Token::new(TokenKind::OpAssign, position, 1),

            // Special Characters
            '\n' => {
                self.line += 1;
                Token::new(TokenKind::LineBreak, position, 1)
            }
            '\0' => Token::new(TokenKind::EOF, position, 0),
            _ => self.read_identifier()?,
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
        assert!(self.position > 0, "wrong lexer cursor position");
        Ok(token)
    }
}

#[cfg(test)]
mod tests {
    use crate::token::TokenKind;
    use indoc::indoc;

    use super::*;
    // use rstest::*;

    type Result<T> = std::result::Result<T, &'static str>;

    // #[rstest]
    // #[case((1,2), 3)]
    // fn it_works(#[case] input: (i32, i32), #[case] expected: i32) {
    //     assert_eq!(expected, add(input.0, input.1));
    // }

    // test next_token
    #[test]
    fn next_token_base() {
        let input = "=+(){},;";
        let tests: Vec<(Token, &str)> = vec![
            (Token::new(TokenKind::OpAssign, 0, 1), "="),
            (Token::new(TokenKind::OpPlus, 1, 1), "+"),
            (Token::new(TokenKind::DelLparen, 2, 1), "("),
            (Token::new(TokenKind::DelRparen, 3, 1), ")"),
            (Token::new(TokenKind::DelLbrace, 4, 1), "{"),
            (Token::new(TokenKind::DelRbrace, 5, 1), "}"),
            (Token::new(TokenKind::DelComma, 6, 1), ","),
            (Token::new(TokenKind::DelSemicolon, 7, 1), ";"),
            (Token::new(TokenKind::EOF, 8, 0), ""),
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            eprintln!("{}", tok.literal.position);
            let literal = lexer.get_literal(tok.literal.position, tok.literal.size);
            assert_eq!(tok.kind, test.0.kind);
            assert_eq!(tok.literal.position, test.0.literal.position);
            assert_eq!(literal, test.1);
        }
    }

    #[test]
    fn tokenizer_skip_space() {
        let input = "  =+()  {},; ";
        let tests: Vec<(Token, &str)> = vec![
            (Token::new(TokenKind::OpAssign, 2, 1), "="),
            (Token::new(TokenKind::OpPlus, 3, 1), "+"),
            (Token::new(TokenKind::DelLparen, 4, 1), "("),
            (Token::new(TokenKind::DelRparen, 5, 1), ")"),
            (Token::new(TokenKind::DelLbrace, 8, 1), "{"),
            (Token::new(TokenKind::DelRbrace, 9, 1), "}"),
            (Token::new(TokenKind::DelComma, 10, 1), ","),
            (Token::new(TokenKind::DelSemicolon, 11, 1), ";"),
            (Token::new(TokenKind::EOF, 12, 0), ""),
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            let literal = lexer.get_literal(tok.literal.position, tok.literal.size);
            // dbg!(literal);
            // dbg!(test.1);
            assert_eq!(tok.kind, test.0.kind);
            assert_eq!(tok.literal.size, test.0.literal.size, "position");
            assert_eq!(tok.literal.position, test.0.literal.position);
            assert_eq!(literal, test.1);
        }
    }

    #[test]
    fn tokenizer_base() {
        let input = indoc! {"

        let five = 5;
        let ten = 10;
        
        let add = fn(x, y) {
            x + y;
        }
        
        let result = add(five, ten);

        "};

        // let mut lexer = Lexer::new(input);
        // lexer.next_token().unwrap();
        // let tok = lexer.next_token().unwrap();
        let tests: Vec<(Token, &str)> = vec![
            (Token::new(TokenKind::LineBreak,0,1),"\n"),
            (Token::new(TokenKind::LetKeyword,1,3), "let"),
            (Token::new(TokenKind::Ident,5,4), "five"),
            (Token::new(TokenKind::OpAssign,10,1), "="),
            (Token::new(TokenKind::LiteralInt(5),12,1), "5"),
            (Token::new(TokenKind::DelSemicolon,13,1), ";"),
            (Token::new(TokenKind::LineBreak,14,1), "\n"),
            (Token::new(TokenKind::LetKeyword,15,3), "let"),
            (Token::new(TokenKind::Ident,19,3), "ten"),
            (Token::new(TokenKind::OpAssign,23,1), "="),
            (Token::new(TokenKind::LiteralInt(10),25,2), "10"),
            (Token::new(TokenKind::DelSemicolon,27,1), ";"),
            (Token::new(TokenKind::LineBreak,28,1), "\n"),
            (Token::new(TokenKind::LineBreak,29,1), "\n"),
            (Token::new(TokenKind::LetKeyword,30,3), "let"),
            (Token::new(TokenKind::Ident,34,3), "add"),
            (Token::new(TokenKind::OpAssign,38,1), "="),
            (Token::new(TokenKind::FnKeyword,40,2), "fn"),
            (Token::new(TokenKind::DelLparen,42,1), "("),
            (Token::new(TokenKind::Ident,43,1), "x"),
            (Token::new(TokenKind::DelComma,44,1), ","),
            (Token::new(TokenKind::Ident,46,1), "y"),
            (Token::new(TokenKind::DelRparen,47,1), ")"),
            (Token::new(TokenKind::DelLbrace,49,1), "{"),
            (Token::new(TokenKind::LineBreak,50,1), "\n"),
            (Token::new(TokenKind::Ident,55,1), "x"),
            (Token::new(TokenKind::OpPlus,57,1), "+"),
            (Token::new(TokenKind::Ident,59,1), "y"),
            (Token::new(TokenKind::DelSemicolon,60,1), ";"),
            (Token::new(TokenKind::LineBreak,61,1), "\n"),
            (Token::new(TokenKind::DelRbrace,62,1), "}"),
            (Token::new(TokenKind::LineBreak,63,1), "\n"),
            (Token::new(TokenKind::LineBreak,64,1), "\n"),
            (Token::new(TokenKind::LetKeyword,65,3), "let"),
            (Token::new(TokenKind::Ident,69,6), "result"),
            (Token::new(TokenKind::OpAssign,76,1), "="),
            (Token::new(TokenKind::Ident,78,3), "add"),
            (Token::new(TokenKind::DelLparen,81,1), "("),
            (Token::new(TokenKind::Ident,82,4), "five"),
            (Token::new(TokenKind::DelComma,86,1), ","),
            (Token::new(TokenKind::Ident,88,3), "ten"),
            (Token::new(TokenKind::DelRparen,91,1), ")"),
            (Token::new(TokenKind::DelSemicolon,92,1), ";"),
            (Token::new(TokenKind::LineBreak,93,1), "\n"),
            (Token::new(TokenKind::LineBreak,94,1), "\n"),
            (Token::new(TokenKind::EOF,95,0), ""),
        ];

        let mut lexer = Lexer::new(input);

        for test in tests {
            let tok = lexer.next_token().unwrap();
            let literal = lexer.get_literal(tok.literal.position, tok.literal.size);
            assert_eq!(tok.kind, test.0.kind, "kind");
            assert_eq!(tok.literal.position, test.0.literal.position, "position");
            assert_eq!(tok.literal.size, test.0.literal.size, "position");
            assert_eq!(literal, test.1, "literal");
        }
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
