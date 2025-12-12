use std::iter::Peekable;
use std::str::CharIndices;
use winnow::stream::AsChar;
use kokako_ast::name::Name;
use kokako_ast::span::Span;
use crate::lexer::lexeme::{IntegerKind, Lexeme, Token};

pub mod lexeme;

pub struct SpannedLexerError {
    pub message: String,
    pub span: Span,
}

pub type SpannedLexerResult = Result<Vec<Lexeme>, SpannedLexerError>;

pub fn lex(input: &str) -> SpannedLexerResult {
    let mut tokens = Vec::new();
    let mut lexer = Lexer::new(input);
    loop {
        match lexer.lex() {
            Lexeme { token: Token::Error(msg), span, } => {
                return if msg.is_empty() {
                    Ok(tokens)
                } else {
                    Err(SpannedLexerError { message: msg, span })
                }
            }
            x => tokens.push(x),
        }
    }
}


struct Lexer<'input> {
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
            '1'..='9' => {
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
            '$' | '%' | '&' | '*' | '+' | '~' | '!' | '\\' | '^' | '#' | '=' | '.' | ':' | '|' | '<' | '>' => {
                self.keyword_operator(start)
            }
            '/' => {
                if let Some((_, '/')) = self.peek() {
                    self.next();
                    let (end, comment) = match self.line_comment(start) {
                        Ok(pair) => pair,
                        Err((end, msg)) => return Lexeme::new(
                            Token::Error(msg),
                            Span::new(start, end, false)
                        )
                    };
                    return Lexeme::new(
                        Token::Comment(comment),
                        Span::new(start, end, true)
                    );
                }
                if let Some((_, '*')) = self.peek() {
                    self.next();
                    let (end, comment) = match self.block_comment(start) {
                        Ok(pair) => pair,
                        Err((end, msg)) => {
                            return Lexeme::new(
                                Token::Error(msg),
                                Span::new(start, end, false)
                            );
                        }
                    };
                    return Lexeme::new(
                        Token::Comment(comment),
                        Span::new(start, end, true)
                    )
                }
                self.keyword_operator(start)
            }
            ',' | ';' | '(' | ')' | '[' | ']' |'{' | '}' | '?' => {
                Lexeme::new(
                    Token::Special(String::from(c)),
                    Span::new(start, start + 1, false)
                )
            }
            'a'..='z' => {
                self.reserved_keyword(start)
            }
            'A'..='Z' => {
                let (end, constructor) = self.identifier(start);

                Lexeme::new(
                    Token::Constructor(Name::new_stem(constructor), String::new()),
                    Span::new(start, end, false)
                )
            }
            '_' => {
                let (end, ident) = self.identifier(start);

                Lexeme::new(
                    Token::Wildcard(Name::new_stem(ident)),
                    Span::new(start, end, true)
                )
            }
            '"' => {
                let start = start + '"'.len_utf8();
                let (end, string) = match self.string(start) {
                    Ok(pair) => pair,
                    Err((end, msg)) => {
                        return Lexeme::new(
                            Token::Error(msg),
                            Span::new(start, end, false)
                        );
                    }
                };
                Lexeme::new(
                    Token::String(string),
                    Span::new(start, end, false)
                )
            }
            '\'' => {
                let start = start + '\''.len_utf8();
                let (end, character) = match self.character(start) {
                    Ok(pair) => pair,
                    Err((end, msg)) => {
                        return Lexeme::new(
                            Token::Error(msg),
                            Span::new(start, end, false)
                        );
                    }
                };
                Lexeme::new(
                    Token::Character(character),
                    Span::new(start, end, false)
                )
            }
            ' ' | '\r' | '\n' | '\t' => {
                let (end, whitespace) = self.whitespace(start);
                Lexeme::new(
                    Token::Whitespace(whitespace),
                    Span::new(start, end, false)
                )
            }
            _ => {
                Lexeme::new(
                    Token::Error(format!("Unexpected character '{}'", c)),
                    Span::new(start, start + 1, false)
                )
            }
        }
    }

    fn reject_character(c : char) -> Result<(), String> {
        let c = c as u32;
        match c {
            0x00..=0x1f | 0x7f | 0x80..= 0x9f => Err(String::from("Invalid Control Characters")),
            _ => Ok(())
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
            "." => {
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

    fn reserved_keyword(&mut self, start: usize) -> Lexeme {
        let (end, ident) = self.identifier(start);
        match ident.as_str() {
            "infix" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "infixr" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "infixl" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "module" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "import" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "as" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "pub" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "abstract" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "type" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "struct" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "alias" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "effect" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "con" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "forall" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "exists" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "some" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "fun" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "fn" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "val" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "var" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "extern" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "if" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "then" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "else" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "elif" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "match" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "return" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "with" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "in" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "handle" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "handler" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "mask" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "ctl" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "final" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "raw" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "override" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "named" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "ctx" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "interface" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "break" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "continue" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "unsafe" => Lexeme::new(
                Token::Keyword(ident, String::new()),
                Span::new(start, end, false)
            ),
            "co" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "div" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "open" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "extend" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "behind" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "linear" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "value" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "reference" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "inline" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "noinline" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "initially" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "finally" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "js" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "c" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "cs" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "file" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "fip" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            "fbip" => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            ),
            _ => Lexeme::new(
                Token::Identifier(Name::new_stem(ident)),
                Span::new(start, end, false)
            )
        }
    }

    fn line_comment(&mut self, start: usize) -> Result<(usize, String), (usize, String)> {
        let mut end = 0;
        while let Some((pos, c)) = self.peek() {
            end = *pos;
            match Self::reject_character(*c) {
                Err(msg) => {
                    return Err((end, msg))
                }
                _ => {}
            }
            if *c != '\r' || *c != '\n' {
                self.next();
                break;
            }
            end += c.len_utf8();
        }
        let line_comment = self.input[start..end].to_string();
        Ok((end, line_comment))
    }

    fn block_comment(&mut self, start: usize) -> Result<(usize, String), (usize, String)> {
        let mut end = 0;
        let mut nesting = 0;
        while let Some((pos, c)) = self.peek() {
            end = *pos;
            match Self::reject_character(*c) {
                Err(msg) => {
                    return Err((end, msg))
                }
                _ => {}
            }
            match c {
                '*' => {
                    end += c.len_utf8();
                    self.next();
                    if let Some((pos, '/')) = self.peek() {
                        if nesting == 0 {
                            return Err((*pos, String::from("unbalanced block comment")))
                        }
                        nesting += 1;
                        end += '/'.len_utf8();
                        self.next();
                        if nesting == 0 {
                            break;
                        }
                    }
                }
                '/' => {
                    end += c.len_utf8();
                    self.next();
                    if let Some((_, '*')) = self.peek() {
                        nesting += 1;
                        end += '*'.len_utf8();
                        self.next();
                    }
                }
                _ => {},
            }
        }
        if nesting != 0 {
            return Err((start, String::from("unterminated block comment")));
        }

        let block_comment = self.input[start..end].to_string();
        Ok((end, block_comment))
    }

    fn digit(&mut self, start: usize) -> (usize, String) {
        let mut end = start + 1;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match c {
                '0'..='9' => {
                    end += c.len_utf8();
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
                    end += c.len_utf8();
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
                    end += c.len_utf8();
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
            self.next();
            match c {
                'a'..='z' | 'A'..='Z' | '-' | '_' | '0'..='9' | '\'' => {
                    end += c.len_utf8();
                }
                _ => break
            }
        }
        while let Some((pos, '\'')) = self.peek() {
            end = *pos + '\''.len_utf8();
            self.next();
        }

        let identifier = self.input[start..end].to_string();
        (end, identifier)
    }

    fn string(&mut self, start: usize) -> Result<(usize, String), (usize, String)> {
        let mut end = start + 1;
        let mut found_end = false;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match Self::reject_character(c) {
                Err(msg) => {
                    return Err((end, msg))
                }
                _ => {}
            }
            match c {
                '"' => {
                    self.next();
                    found_end = true;
                    break
                },
                '\\' => {
                    end += c.len_utf8();
                    self.next();
                    match self.peek() {
                        Some((_, '\\')) => {
                            end += '\\'.len_utf8();
                            self.next();
                        }
                        Some((_, 'n')) => {
                            end += 'n'.len_utf8();
                            self.next();
                        }
                        Some((_, 'r')) => {
                            end += 'r'.len_utf8();
                            self.next();
                        }
                        Some((_, 't')) => {
                            end += 't'.len_utf8();
                            self.next();
                        }
                        Some((_, '"')) => {
                            end += '"'.len_utf8();
                            self.next();
                        }
                        _ => return Err((end, String::from("Malformed string escape sequence")))
                    }
                }
                _ => {
                    self.next();
                }
            }
        }
        if !found_end {
            return Err((end, String::from("Unterminated string")));
        }
        let string = self.input[start..end].to_string();
        Ok((end, string))
    }

    fn character(&mut self, start: usize) -> Result<(usize, String), (usize, String)> {
        let mut end = start + 1;
        let mut found_end = false;
        while let Some((pos, c)) = self.peek() {
            let c = *c;
            end = *pos;
            match Self::reject_character(c) {
                Err(msg) => {
                    return Err((end, msg))
                }
                _ => {}
            }
            match c {
                '\'' => {
                    self.next();
                    found_end = true;
                }
                '\\' => {
                    end += c.len_utf8();
                    self.next();
                    match self.peek() {
                        Some((_, '\\')) => {
                            end += '\\'.len_utf8();
                            self.next();
                        }
                        Some((_, 'n')) => {
                            end += '\n'.len_utf8();
                            self.next();
                        }
                        Some((_, 'r')) => {
                            end += '\r'.len_utf8();
                            self.next();
                        }
                        Some((_, 't')) => {
                            end += '\t'.len_utf8();
                            self.next();
                        }
                        Some((_, '\'')) => {
                            end += '\''.len_utf8();
                            self.next();
                        }
                        _ => return Err((end, String::from("Malformed character escape sequence")))
                    }
                }
                _ => {
                    self.next();
                },
            }
        }
        if !found_end {
            return Err((end, String::from("Unterminated character")));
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
                    end += c.len_utf8();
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
            } else if c == '\n' {
                end += c.len_utf8();
                self.next();
                break;
            }
            end += c.len_utf8();
            self.next();
        }
        let whitespace = self.input[start..end].to_string();
        (end, whitespace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::lexeme::{Token, IntegerKind};

    #[test]
    fn integer_decimal_is_integer_decimal_kind() {
        let mut lexer = Lexer::new("123");
        let lex = lexer.lex();
        match lex.token {
            Token::Integer(_, string, IntegerKind::Decimal) => {
                assert_eq!(string, "123", "Missing input");
            }
            other => panic!("expected decimal integer, got {:?}", other),
        }
    }
    #[test]
    fn integer_decimal_is_only_integer() {
        let mut lexer = Lexer::new("123 ");
        let lex = lexer.lex();
        match lex.token {
            Token::Integer(_, string, IntegerKind::Decimal) => {
                assert_eq!(string, "123", "Missing input");
            }
            other => panic!("expected decimal integer, got {:?}", other),
        }
    }

    #[test]
    fn float_is_float() {
        let mut lexer = Lexer::new("3.14");
        let lex = lexer.lex();
        match lex.token {
            Token::Float(_, string) => {
                assert_eq!(string, "3.14", "Missing Input");
            }
            other => panic!("expected float token, got {:?}", other),
        }
    }

    #[test]
    fn keyword_module_is_keyword() {
        let mut lexer = Lexer::new("module");
        let lex = lexer.lex();
        match lex.token {
            Token::Keyword(ref id, _) if id == "module" => {}
            other => panic!("expected keyword 'module', got {:?}", other),
        }
    }

    #[test]
    fn plus_is_operator() {
        let mut lexer = Lexer::new("+");
        let lex = lexer.lex();
        match lex.token {
            Token::Operator(_) => {}
            other => panic!("expected operator, got {:?}", other),
        }
    }

    #[test]
    fn underscore_is_wildcard() {
        let mut lexer = Lexer::new("_");
        let lex = lexer.lex();
        match lex.token {
            Token::Wildcard(_) => {}
            other => panic!("expected wildcard, got {:?}", other),
        }
    }

    #[test]
    fn paren_is_special() {
        let mut lexer = Lexer::new("(");
        let lex = lexer.lex();
        match lex.token {
            Token::Special(s) if s == "(" => {}
            other => panic!("expected special '(', got {:?}", other),
        }
    }

    #[test]
    fn line_comment_produces_comment() {
        let mut lexer = Lexer::new("// hello");
        let lex = lexer.lex();
        match lex.token {
            Token::Comment(_) => {}
            other => panic!("expected comment token, got {:?}", other),
        }
    }

    #[test]
    fn string_and_character_tokens() {
        let mut lex1 = Lexer::new("\"hi\"");
        let t1 = lex1.lex();
        match t1.token {
            Token::String(_) => {}
            other => panic!("expected string token, got {:?}", other),
        }

        let mut lex2 = Lexer::new("'a'");
        let t2 = lex2.lex();
        match t2.token {
            Token::Character(_) => {}
            other => panic!("expected character token, got {:?}", other),
        }
    }
}