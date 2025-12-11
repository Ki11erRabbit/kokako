use std::hash::{DefaultHasher, Hash, Hasher};
use winnow::stream::AsChar;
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
pub struct Name {
    /// something like `std/core`
    pub module_name: String,
    pub module_hash: u64,
    /// something like `int`
    pub local_name_qualifier: String,
    pub local_hash_qualifier: u64,
    /// something like `show`
    pub stem_name : String,
    pub stem_hash: u64,
}

impl Name {
    pub fn new_stem(stem_name: String) -> Self {
        let mut hasher = DefaultHasher::new();
        stem_name.hash(&mut hasher);
        let stem_hash = hasher.finish();
        let mut hasher = DefaultHasher::new();
        String::new().hash(&mut hasher);
        let empty_hash = hasher.finish();
        Name {
            module_name: String::new(),
            module_hash: empty_hash,
            local_name_qualifier: String::new(),
            local_hash_qualifier: empty_hash,
            stem_name,
            stem_hash,
        }
    }

    pub fn new(module_name: String, local_name_qualifier: String, stem_name: String) -> Self {
        let mut hasher = DefaultHasher::new();
        module_name.hash(&mut hasher);
        let module_hash = hasher.finish();
        let mut hasher = DefaultHasher::new();
        local_name_qualifier.hash(&mut hasher);
        let local_hash_qualifier = hasher.finish();
        let mut hasher = DefaultHasher::new();
        stem_name.hash(&mut hasher);
        let stem_hash = hasher.finish();
        Self {
            module_name,
            module_hash,
            local_name_qualifier,
            local_hash_qualifier,
            stem_name,
            stem_hash,
        }
    }
}

impl std::fmt::Debug for Name {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.module_name.is_empty() {
            write!(f, "{}{}", self.local_name_qualifier, self.stem_name )
        } else if self.local_name_qualifier.is_empty() && self.stem_name.is_empty() {
            write!(f, "{}", self.module_name)
        } else {
            write!(f, "{}/{}{}", self.module_name, self.local_name_qualifier, self.stem_name)
        }
    }
}

pub type ModuleName = Name;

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
    Character(char, String),
    String(String),
    Identifier(Name),
    Constructor(Name, String),
    Operator(Name),
    PrefixOperator(Name),
    IdentifierOperator(Name),
    Wildcard(Name),
    Keyword(String, String),
    Special(String),
    Comment(String),
    Whitespace(String),
    Module(ModuleName, ModuleName),
    TypedIdentifier(Name, String),
    InsertedLeftCurly,
    InsertedRightCurly,
    InsertedSemicolon,
    Error(String)
}

impl std::fmt::Debug for Token {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Integer(_, s, _) => write!(f, "{}", s),
            Token::Float(float, _) => write!(f, "{}", float),
            Token::Character(c, _) => write!(f, "{}", c),
            Token::String(s) => write!(f, "{:?}", s),
            Token::Identifier(i) => write!(f, "identifier \"{:?}\"", i),
            Token::Constructor(i, _) => write!(f, "constructor \"{:?}\"", i),
            Token::Operator(i) => write!(f, "operator \"{:?}\"", i),
            Token::PrefixOperator(i) => write!(f, "prefix operator \"{:?}\"", i),
            Token::IdentifierOperator(i) => write!(f, "identifier (operator) \"{:?}\"", i),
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
            Token::InsertedLeftCurly => write!(f, "start of statements ('{{')"),
            Token::InsertedRightCurly => write!(f, "end of statements ('}}')"),
            Token::InsertedSemicolon => write!(f, "end of statement (';')"),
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