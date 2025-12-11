use std::iter::Peekable;
use std::str::CharIndices;
use winnow::stream::AsChar;
use kokako_ast::span::Span;
use crate::lexer::lexeme::{IntegerKind, Lexeme, Name, Token};

mod lexeme;

pub struct Lexer<'input> {
    input: &'input str,
    iter: Peekable<CharIndices<'input>>,
}

impl<'input> Lexer<'input> {
    pub fn new(input: &'input str) -> Self {
        Lexer {
            input,
            iter: input.char_indices().peekable(),
        }
    }

    fn peek(&mut self) -> Option<&(usize, char)> {
        self.iter.peek()
    }

    fn next(&mut self) -> Option<(usize, char)> {
        self.iter.next()
    }
    pub fn lex(&mut self) -> Lexeme {
        let (start, c) = match self.next() {
            Some(pair) => pair,
            None => return Lexeme::new(
                Token::Error(String::new()),
                Span::new(0, 0, true)
            ),
        };

        match c {
            '0' => {
                self.number(start, c)
            }
            '-' => {
                let Some((_, c)) = self.peek() else {
                    return Lexeme::new(
                        Token::Error(String::from("Unexpected end of input")),
                        Span::new(start, start + 1, false)
                    );
                };
                let c = *c;
                if c.is_dec_digit() || c.is_hex_digit() {
                    self.next();
                    return self.number(start, c);
                }
                self.keyword_operator(start)
            }
            '$' | '%' | '&' | '*' | '+' | '~' | '!' | '\\' | '^' | '#' | '=' | '.' | ':' | '<' | '>' | '|' | '/' => {
                self.keyword_operator(start)
            }
        }
    }

    fn number(&mut self, start: usize, c: char) -> Lexeme {
        match c {
            '0' => {
                let Some((end, c)) = self.peek() else {
                    return Lexeme::new(
                        Token::Integer(0, String::from("0"), IntegerKind::Decimal),
                        Span::new(start, start + 1, false)
                    );
                };
                let end = *end;
                let c = *c;
                match c {
                    'x' | 'X' => {
                        self.next();
                        let (end, hex_digit) = self.hex_digit(start);
                        let digit = match hex_digit.parse() {
                            Ok(digit) => digit,
                            Err(_) => unreachable!("somehow got a bad hex digit")
                        };
                        Lexeme::new(
                            Token::Integer(digit, hex_digit, IntegerKind::Decimal),
                            Span::new(start, end, false)
                        )
                    }
                    'b' | 'B' => {
                        self.next();
                        let (end, bin_digit) = self.binary(start);
                        let digit = match bin_digit.parse() {
                            Ok(digit) => digit,
                            Err(_) => unreachable!("somehow got a bad binary digit")
                        };
                        Lexeme::new(
                            Token::Integer(digit, bin_digit, IntegerKind::Binary),
                            Span::new(start, end, false)
                        )
                    }
                    '.' => {
                        self.next();
                        let (end, dec_digit) = self.digit(start);
                        let float = match dec_digit.parse() {
                            Ok(f) => f,
                            Err(_) => unreachable!("somehow got a bad floating point number"),
                        };
                        Lexeme::new(
                            Token::Float(float, dec_digit),
                            Span::new(start, end, false)
                        )
                    }
                    _ => Lexeme::new(
                        Token::Integer(0, String::from("0"), IntegerKind::Decimal),
                        Span::new(start, end, false)
                    )
                }
            }
            '1'..='9' => {
                let (end, dec_digit) = self.digit(start);
                match self.peek() {
                    Some((_, '.')) => {
                        self.next();
                        let (end, float_digit) = self.digit(start);
                        let float = match dec_digit.parse() {
                            Ok(float) => float,
                            Err(_) => unreachable!("somehow got a bad floating point number")
                        };
                        Lexeme::new(
                            Token::Float(float, float_digit),
                            Span::new(start, end, false)
                        )
                    }
                    _ => {
                        let digit = match dec_digit.parse() {
                            Ok(digit) => digit,
                            Err(_) => unreachable!("somehow got a bad decimal digit")
                        };
                        Lexeme::new(
                            Token::Integer(digit, dec_digit, IntegerKind::Decimal),
                            Span::new(start, end, false)
                        )
                    }
                }
            }
            '-' => {
                let Some((_, c)) = self.next() else {
                    panic!("failed to check for a number after '-'");
                };
                self.number(start, c)
            }
            _ => unreachable!("failed to check for a number first")
        }
    }

    fn keyword_operator(&mut self, start: usize) -> Lexeme {
        let (end, symbols) = self.symbols(start);
        match symbols.as_str() {
            "->" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            "<-" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            "=" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            ":=" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            ":" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            "|" => {
                Lexeme::new(
                    Token::Keyword(symbols, String::new()),
                    Span::new(start, end, false)
                )
            }
            _ => Lexeme::new(
                Token::Operator(Name::new_stem(symbols)),
                Span::new(start, end, false)
            )
        }
    }

    fn digit(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '0'..='9' => {
                    self.next();
                }
                _ => break
            }
        }
        let digit = self.input[start..end].to_string();
        (end, digit)
    }

    fn hex_digit(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '0'..='9' | 'a'..='f' | 'A'..='F' => {
                    self.next();
                }
                _ => break
            }
        }
        let digit = self.input[start..end].to_string();
        (end, digit)
    }

    fn binary(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '0'..='1' => {
                    self.next();
                }
                _ => break
            }
        }
        let digit = self.input[start..end].to_string();
        (end, digit)
    }

    fn identifier(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                'a'..='z' | 'A'..='Z' | '-' | '_' | '0'..='9' | '\'' => {
                    self.next();
                }
                _ => break
            }
        }
        let identifier = self.input[start..end].to_string();
        (end, identifier)
    }

    fn string(&mut self, start: usize) -> Result<(usize, String), String> {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '"' => break,
                '\\' => {
                    self.next();
                    match self.peek() {
                        Some((_, '\\')) => {
                            self.next();
                        }
                        Some((_, 'n')) => {
                            self.next();
                        }
                        Some((_, 'r')) => {
                            self.next();
                        }
                        Some((_, 't')) => {
                            self.next();
                        }
                        Some((_, '"')) => {
                            self.next();
                        }
                        _ => return Err(String::from("Malformed string escape sequence"))
                    }
                }
                _ => {
                    self.next();
                }
            }
        }
        let string = self.input[start..end].to_string();
        Ok((end, string))
    }

    fn character(&mut self, start: usize) -> Result<(usize, String), String> {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '\\' => {
                    self.next();
                    match self.peek() {
                        Some((_, '\\')) => {
                            self.next();
                        }
                        Some((_, 'n')) => {
                            self.next();
                        }
                        Some((_, 'r')) => {
                            self.next();
                        }
                        Some((_, 't')) => {
                            self.next();
                        }
                        Some((_, '\'')) => {
                            self.next();
                        }
                        _ => return Err(String::from("Malformed character escape sequence"))
                    }
                }
                _ => {
                    self.next();
                },
            }
        }
        let character = self.input[start..end].to_string();
        Ok((end, character))
    }

    fn symbols(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '$' | '%' | '&' | '*' | '+' | '~' | '!' | '\\' | '^' | '#' | '=' | '.' | ':' | '-' | '<' | '>' | '|' | '/' => {
                    self.next();
                }
                _ => break,
            }
        }
        let symbols = self.input[start..end].to_string();
        (end, symbols)
    }

    fn whitespace(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            if !c.is_whitespace() {
                break;
            }
        }
        let whitespace = self.input[start..end].to_string();
        (end, whitespace)
    }
}