use std::hash::{DefaultHasher, Hash, Hasher};
use winnow::stream::AsChar;
use kokako_ast::name::{ModuleName, Name};
use kokako_ast::span::Span;

fn is_id_start_char(c: char) -> bool {
    if c.is_alpha() || c == '_' || c == '@' || c == '-' {
        true
    } else {
        false
    }
}

fn is_id_end_char(c: char) -> bool {
    if c.is_alphanumeric() || c == '_' || c == '@' || c == '-' {
        true
    } else {
        false
    }
}

fn is_symbol_id(s : &str) -> bool {
    if s.is_empty() {
        false
    } else {
        let first_char = s.chars().next().unwrap();
        let last_char = s.chars().last().unwrap();
        !(is_id_start_char(first_char)) || !(is_id_end_char(last_char))
    }
}

fn wrap_id(id: &str) -> String {
    if is_symbol_id(id) {
        format!("({})", id)
    } else {
        id.to_owned()
    }
}

#[derive(PartialEq)]
pub enum IntegerKind {
    Decimal,
    Hexadecimal,
    Binary,
}


#[derive(PartialEq)]
pub enum Token {
    Integer(i128, String, IntegerKind),
    Float(f64, String),
    Character(String),
    String(String),
    Identifier(Name),
    Constructor(Name, String),
    Operator(Name),
    Wildcard(Name),
    Keyword(String, String),
    Special(String),
    Comment(String),
    Whitespace(String),
    Module(ModuleName, ModuleName),
    TypedIdentifier(Name, String),
    Error(String)
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Integer(_, s, _) => write!(f, "{}", s),
            Token::Float(float, _) => write!(f, "{}", float),
            Token::Character(c) => write!(f, "{}", c),
            Token::String(s) => write!(f, "{:?}", s),
            Token::Identifier(i) => write!(f, "identifier \"{:?}\"", i),
            Token::Constructor(i, _) => write!(f, "constructor \"{:?}\"", i),
            Token::Operator(i) => write!(f, "operator \"{:?}\"", i),
            Token::Wildcard(i) => write!(f, "wildcard \"{:?}\"", i),
            Token::Keyword(id, documentation) => {
                if documentation.is_empty() {
                    write!(f, "keyword \"{}\"", id)
                } else {
                    write!(f, "keyword \"{}\" ({})", id, documentation)
                }
            }
            Token::Special(s) => write!(f, "\"{}\"", s),
            Token::Comment(s) => write!(f, "comment \"{}\"", s),
            Token::Whitespace(_) => write!(f, "white"),
            Token::Module(id, _) => write!(f, "module \"{:?}\"", id),
            Token::TypedIdentifier(id, typ) => write!(f, "typeid {:?} : {}", id, typ),
            Token::Error(e) => write!(f, "{}", e),
        }
    }
}

#[derive(PartialEq)]
pub struct Lexeme {
    pub token: Token,
    pub span: Span,
}


impl Lexeme {
    pub fn new(token: Token, span: Span) -> Self {
        Lexeme { token, span }
    }
}