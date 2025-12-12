use crate::name::Name;
use crate::{Source, Visibility};
use crate::span::Span;



pub struct Program {
    pub source: Source,
    pub name: Name,
    pub name_span: Span,
    pub type_defs: Vec<TypeDef>,
    pub type_aliases: Vec<TypeAlias>,
    pub functions: Vec<Function>,
    pub imports: Vec<Import>,
    pub externals: Vec<External>,
    pub documentation: String,
}

pub enum TypeDef {
    Recursive(NewType),
    NonRecursive(NewType),
}

pub struct NewType {
    pub span: Span,
    pub kind: NewTypeKind,
    pub type_vars: Vec<Type>,
    pub visibility: Visibility,
    pub documentation: String,
}

pub enum NewTypeKind {
    Sum(SumType),
    Product(ProductType),
}

pub struct SumType {
    pub constructors: Vec<Variant>
}

pub struct Variant {
    pub span: Span,
    pub name: Name,
    pub members: Vec<Member>,
}

pub struct ProductType {
    pub members: Vec<Member>
}

pub struct Member {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Name,
    pub name_span: Span,
    pub ty: Type,
}

pub enum TypeQuantifier {
    Some,
    Forall,
    Exists,
}

pub enum Type {
    Quantified {
        quantifier: TypeQuantifier,
        variable: TypeBinder,
        r#type: Box<Type>,
        span: Span,
    },
    Function {
        parameters: Vec<Type>,
        effects: Vec<Type>,
        return_type: Box<Type>,
        span: Span,
    },
    Application {
        primary: Box<Type>,
        arguments: Vec<Type>,
        span: Span,
    },
    Variable {
        name: Name,
        span: Span,
    },
    Tuple {
        types: Vec<Type>,
    }
}

pub struct TypeBinder {
    pub name: Name,
    pub name_span: Span,
    pub span: Span,
    pub kind: Kind,
}

pub enum Kind {
    Constructor(Name, Span),
    Arrow(Box<Kind>, Box<Kind>),
    // There is no explicit kind annotation
    None
}

pub struct TypeAlias {
    pub span: Span,
    pub alias: Type,
    pub alias_span: Span,
    pub target: Type,
    pub target_span: Span,
}

pub enum Function {
    Native(NativeFunction),
    Extern(ExternalFunction),
}

pub struct NativeFunction {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Name,
    pub args: FunctionArgs,
    pub effects: Vec<Type>,
    pub return_type: Type,
    pub body: Vec<Expression>,
    pub body_span: Span,
}

pub struct ExternalFunction {
    pub span: Span,
    pub visibility: Visibility,
    pub name: Name,
    pub args: FunctionArgs,
    pub effects: Vec<Type>,
    pub return_type: Type,
    pub body: String,
    pub body_span: Span,
}

pub struct FunctionArgs {
    pub span: Span,
    pub args: Vec<FunctionArgument>
}

pub struct FunctionArg {
    pub span: Span,
    pub implicit: bool,
    pub name: String,
    pub ty: Type,
    pub default: Option<Expression>,
}