//! 🧩️ Precedence parser with an explicit stack, so no input deepens the call stack.
use semio_s_trinity_port_graph_rewriting::{BinaryOperator, Expression, Function, PropertyValue, UnaryOperator};

use crate::lexer::{self, content, keyword, Class, Lexeme, MAXIMUM_BYTES, MAXIMUM_TOKENS};

/// 🪆️ Most brackets, calls, lists and prefix operators around one operand; operator chains do not count.
pub const MAXIMUM_DEPTH: usize = 32;

/// 🔖️ What is wrong with a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    TooLong,
    TooManyTokens,
    TooDeep,
    UnexpectedCharacter,
    UnterminatedText,
    UnterminatedName,
    UnknownEscape,
    InvalidNumber,
    EmptyName,
    ExpectedOperand,
    ExpectedOperator,
    ExpectedProperty,
    ExpectedVariable,
    ExpectedList,
    UnclosedBracket,
    ChainedComparison,
    MisplacedNot,
    UnknownFunction,
    ArgumentCount,
}

impl Code {
    /// 🏷️ The language-neutral name of the code.
    pub fn name(self) -> &'static str {
        match self {
            Self::TooLong => "too-long",
            Self::TooManyTokens => "too-many-tokens",
            Self::TooDeep => "too-deep",
            Self::UnexpectedCharacter => "unexpected-character",
            Self::UnterminatedText => "unterminated-text",
            Self::UnterminatedName => "unterminated-name",
            Self::UnknownEscape => "unknown-escape",
            Self::InvalidNumber => "invalid-number",
            Self::EmptyName => "empty-name",
            Self::ExpectedOperand => "expected-operand",
            Self::ExpectedOperator => "expected-operator",
            Self::ExpectedProperty => "expected-property",
            Self::ExpectedVariable => "expected-variable",
            Self::ExpectedList => "expected-list",
            Self::UnclosedBracket => "unclosed-bracket",
            Self::ChainedComparison => "chained-comparison",
            Self::MisplacedNot => "misplaced-not",
            Self::UnknownFunction => "unknown-function",
            Self::ArgumentCount => "argument-count",
        }
    }
}

/// 🩻️ A code and the byte span it concerns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub code: Code,
    pub start: usize,
    pub end: usize,
}

/// 🧰️ Every function with its name and argument count bounds.
pub(crate) const FUNCTIONS: [(&str, Function, usize, usize); 13] = [
    ("min", Function::Min, 1, usize::MAX),
    ("max", Function::Max, 1, usize::MAX),
    ("abs", Function::Abs, 1, 1),
    ("floor", Function::Floor, 1, 1),
    ("ceil", Function::Ceil, 1, 1),
    ("round", Function::Round, 1, 1),
    ("sin", Function::Sin, 1, 1),
    ("cos", Function::Cos, 1, 1),
    ("length", Function::Length, 1, 1),
    ("contains", Function::Contains, 2, 2),
    ("startsWith", Function::StartsWith, 2, 2),
    ("endsWith", Function::EndsWith, 2, 2),
    ("coalesce", Function::Coalesce, 1, usize::MAX),
];

/// 📐️ The name of the one function that takes a variable.
pub(crate) const DEGREE: &str = "degree";

/// ⚖️ Binary operators with their spelling and precedence.
pub(crate) const BINARY: [(&str, BinaryOperator, u8); 13] = [
    ("or", BinaryOperator::Or, 1),
    ("and", BinaryOperator::And, 2),
    ("=", BinaryOperator::Equal, COMPARISON),
    ("!=", BinaryOperator::NotEqual, COMPARISON),
    ("<", BinaryOperator::Less, COMPARISON),
    ("<=", BinaryOperator::LessEqual, COMPARISON),
    (">", BinaryOperator::Greater, COMPARISON),
    (">=", BinaryOperator::GreaterEqual, COMPARISON),
    ("+", BinaryOperator::Add, 5),
    ("-", BinaryOperator::Subtract, 5),
    ("*", BinaryOperator::Multiply, 6),
    ("/", BinaryOperator::Divide, 6),
    ("%", BinaryOperator::Modulo, 6),
];

pub(crate) const NOT: u8 = 3;
pub(crate) const COMPARISON: u8 = 4;
pub(crate) const NEGATE: u8 = 7;

#[derive(Clone)]
enum Frame {
    Prefix(UnaryOperator),
    Binary(BinaryOperator, u8),
    Group(Lexeme),
    List { base: usize, open: Lexeme },
    Call { function: usize, base: usize, name: Lexeme },
}

#[derive(Clone)]
enum State {
    Operand,
    Name(Lexeme),
    Property(Lexeme),
    Member(String, String),
    Port(String, String),
    Signed,
    Variable(Lexeme),
    Close(Lexeme, String),
    List(Lexeme),
    Operator,
}

/// ❓️ What a parser can take next.
#[derive(PartialEq, Eq)]
pub(crate) enum Expects {
    Operand,
    Variable,
    List,
    Operator,
    Other,
}

/// 🚂️ The parser as a state machine over lexemes.
#[derive(Clone)]
pub(crate) struct Parser<'a> {
    text: &'a str,
    operands: Vec<Expression>,
    frames: Vec<Frame>,
    nesting: usize,
    state: State,
    closed_list: bool,
    pub variables: Vec<(usize, usize)>,
}

fn error<T>(code: Code, lexeme: Lexeme) -> Result<T, SyntaxError> {
    Err(SyntaxError { code, start: lexeme.start, end: lexeme.end })
}

fn numeric(spelled: &str, negative: bool) -> PropertyValue {
    let digits = spelled.trim_start_matches('0');
    let large = spelled.bytes().all(|byte| byte.is_ascii_digit()) && (digits.len() > 16 || digits.len() == 16 && digits > "9007199254740991");
    if large {
        let value = if negative { format!("-{digits}") } else { digits.to_string() };
        PropertyValue::integer(&value).expect("lexed integer")
    } else {
        let number: f64 = spelled.parse().unwrap_or_default();
        PropertyValue::Number(if negative { -number } else { number })
    }
}

/// 🔢️ Reads one signed numeric value, without allowing an expression.
pub fn parse_number(text: &str) -> Option<PropertyValue> {
    let text = text.trim();
    let (negative, token) = if let Some(rest) = text.strip_prefix('-') { (true, rest) } else { (false, text.strip_prefix('+').unwrap_or(text)) };
    let lexeme = lexer::next(token, 0)?;
    if lexeme.start != 0 || lexeme.end != token.len() || lexeme.class != Class::Number || lexeme.defect.is_some() {
        return None;
    }
    Some(numeric(token, negative))
}

impl<'a> Parser<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self { text, operands: Vec::new(), frames: Vec::new(), nesting: 0, state: State::Operand, closed_list: false, variables: Vec::new() }
    }

    pub(crate) fn expects(&self) -> Expects {
        match self.state {
            State::Operand => Expects::Operand,
            State::Variable(_) => Expects::Variable,
            State::List(_) => Expects::List,
            State::Operator | State::Member(..) => Expects::Operator,
            _ => Expects::Other,
        }
    }

    fn compares(&self) -> bool {
        let looser = self.frames.iter().rev().find(|frame| !matches!(frame, Frame::Prefix(UnaryOperator::Negate)) && !matches!(frame, Frame::Binary(_, precedence) if *precedence > COMPARISON));
        self.closed_list || matches!(looser, Some(Frame::Binary(_, COMPARISON)))
    }

    /// ✅️ Whether an operator of this precedence may follow a complete operand.
    pub(crate) fn allows(&self, precedence: u8) -> bool {
        match precedence {
            COMPARISON => !self.compares(),
            tighter if tighter > COMPARISON => !self.closed_list,
            _ => true,
        }
    }

    /// 🚫️ Whether `not` may start the operand expected here.
    pub(crate) fn allows_not(&self) -> bool {
        match self.frames.last() {
            Some(Frame::Binary(_, precedence)) => *precedence <= NOT,
            Some(Frame::Prefix(operator)) => *operator == UnaryOperator::Not,
            _ => true,
        }
    }

    fn spelled(&self, lexeme: Lexeme) -> &'a str {
        &self.text[lexeme.start..lexeme.end]
    }

    fn operator(&self, lexeme: Lexeme) -> Option<(BinaryOperator, u8)> {
        let spelled = self.spelled(lexeme);
        BINARY.iter().find(|(word, _, _)| word.eq_ignore_ascii_case(spelled)).map(|(_, operator, precedence)| (*operator, *precedence))
    }

    fn pop(&mut self) -> Expression {
        self.operands.pop().unwrap_or(Expression::Literal(PropertyValue::Null))
    }

    fn nest(&mut self, frame: Frame, at: Lexeme) -> Result<(), SyntaxError> {
        if self.nesting == MAXIMUM_DEPTH {
            return error(Code::TooDeep, at);
        }
        self.nesting += 1;
        self.frames.push(frame);
        Ok(())
    }

    fn unnest(&mut self) {
        self.frames.pop();
        self.nesting -= 1;
    }

    fn reduce(&mut self, minimum: u8) {
        while let Some(frame) = self.frames.last() {
            match *frame {
                Frame::Prefix(operator) if minimum <= if operator == UnaryOperator::Not { NOT } else { NEGATE } => {
                    self.unnest();
                    let operand = Box::new(self.pop());
                    self.operands.push(Expression::Unary { operator, operand });
                }
                Frame::Binary(operator, precedence) if minimum <= precedence => {
                    self.frames.pop();
                    let right = Box::new(self.pop());
                    let left = Box::new(self.pop());
                    self.operands.push(Expression::Binary { operator, left, right });
                }
                _ => break,
            }
        }
    }

    fn call(&mut self, function: usize, base: usize, name: Lexeme) -> Result<(), SyntaxError> {
        let (_, called, least, most) = FUNCTIONS[function];
        let count = self.operands.len() - base;
        if count < least || count > most {
            return error(Code::ArgumentCount, name);
        }
        let arguments = self.operands.split_off(base);
        self.operands.push(Expression::Call { function: called, arguments });
        Ok(())
    }

    fn close(&mut self, lexeme: Lexeme, symbol: &str) -> Result<(), SyntaxError> {
        self.reduce(0);
        match (self.frames.last().cloned(), symbol) {
            (Some(Frame::Group(_)), ")") => {}
            (Some(Frame::Call { function, base, name }), ")") => self.call(function, base, name)?,
            (Some(Frame::Call { .. } | Frame::List { .. }), ",") => {
                self.state = State::Operand;
                return Ok(());
            }
            (Some(Frame::List { base, .. }), "]") => {
                let options = self.operands.split_off(base);
                let value = Box::new(self.pop());
                self.operands.push(Expression::In { value, options });
            }
            _ => return error(Code::ExpectedOperator, lexeme),
        }
        self.unnest();
        self.closed_list = symbol == "]";
        self.state = State::Operator;
        Ok(())
    }

    fn atom(&mut self, expression: Expression) -> Result<(), SyntaxError> {
        self.operands.push(expression);
        Ok(())
    }

    fn operand(&mut self, lexeme: Lexeme) -> Result<(), SyntaxError> {
        let spelled = self.spelled(lexeme);
        let literal = |value| Expression::Literal(value);
        self.state = State::Operator;
        self.closed_list = false;
        match lexeme.class {
            Class::Number => self.atom(literal(numeric(spelled, false))),
            Class::Text => self.atom(literal(PropertyValue::String(content(spelled)))),
            Class::Parameter => self.atom(Expression::Parameter(content(spelled))),
            Class::Word if spelled.eq_ignore_ascii_case("true") => self.atom(literal(PropertyValue::Bool(true))),
            Class::Word if spelled.eq_ignore_ascii_case("false") => self.atom(literal(PropertyValue::Bool(false))),
            Class::Word if spelled.eq_ignore_ascii_case("null") => self.atom(literal(PropertyValue::Null)),
            Class::Word if spelled.eq_ignore_ascii_case("not") => {
                if !self.allows_not() {
                    return error(Code::MisplacedNot, lexeme);
                }
                self.state = State::Operand;
                self.nest(Frame::Prefix(UnaryOperator::Not), lexeme)
            }
            Class::Word if keyword(spelled) => error(Code::ExpectedOperand, lexeme),
            Class::Word | Class::Quoted => {
                self.state = State::Name(lexeme);
                Ok(())
            }
            Class::Symbol("-") if lexer::next(self.text, lexeme.end).is_some_and(|next| next.class == Class::Number) => {
                self.state = State::Signed;
                Ok(())
            }
            Class::Symbol("-") => {
                self.state = State::Operand;
                self.nest(Frame::Prefix(UnaryOperator::Negate), lexeme)
            }
            Class::Symbol("(") => {
                self.state = State::Operand;
                self.nest(Frame::Group(lexeme), lexeme)
            }
            _ => error(Code::ExpectedOperand, lexeme),
        }
    }

    pub(crate) fn feed(&mut self, lexeme: Lexeme) -> Result<(), SyntaxError> {
        if let Some(defect) = lexeme.defect {
            return Err(defect);
        }
        match (self.state.clone(), lexeme.class) {
            (State::Operand, Class::Symbol(symbol @ (")" | "]"))) => {
                if matches!(self.frames.last(), Some(Frame::Call { base, .. } | Frame::List { base, .. }) if *base == self.operands.len()) {
                    self.close(lexeme, symbol)
                } else {
                    error(Code::ExpectedOperand, lexeme)
                }
            }
            (State::Operand, _) => self.operand(lexeme),
            (State::Signed, _) => {
                self.state = State::Operator;
                self.closed_list = false;
                self.atom(Expression::Literal(numeric(self.spelled(lexeme), true)))
            }
            (State::Member(var, port), Class::Symbol(".")) => {
                self.pop();
                self.state = State::Port(var, port);
                Ok(())
            }
            (State::Member(..), _) => {
                self.state = State::Operator;
                self.feed(lexeme)
            }
            (State::Port(var, port), Class::Word | Class::Quoted) => {
                self.state = State::Operator;
                self.atom(Expression::PortProperty { var, port, property: content(self.spelled(lexeme)) })
            }
            (State::Port(..), _) => error(Code::ExpectedProperty, lexeme),
            (State::Name(name), Class::Symbol(".")) => {
                self.state = State::Property(name);
                Ok(())
            }
            (State::Name(name), Class::Symbol("(")) if name.class == Class::Word && self.spelled(name) == DEGREE => {
                if self.nesting == MAXIMUM_DEPTH {
                    return error(Code::TooDeep, lexeme);
                }
                self.state = State::Variable(name);
                Ok(())
            }
            (State::Name(name), Class::Symbol("(")) if name.class == Class::Word => {
                let Some(function) = FUNCTIONS.iter().position(|(word, ..)| *word == self.spelled(name)) else { return error(Code::UnknownFunction, name) };
                self.state = State::Operand;
                self.nest(Frame::Call { function, base: self.operands.len(), name }, lexeme)
            }
            (State::Name(_), _) => error(Code::ExpectedProperty, lexeme),
            (State::Property(name), Class::Word | Class::Quoted) => {
                self.variables.push((name.start, name.end));
                let (var, property) = (content(self.spelled(name)), content(self.spelled(lexeme)));
                self.state = State::Member(var.clone(), property.clone());
                self.closed_list = false;
                self.atom(Expression::Property { var, property })
            }
            (State::Property(_), _) => error(Code::ExpectedProperty, lexeme),
            (State::Variable(name), Class::Word | Class::Quoted) if lexeme.class == Class::Quoted || !keyword(self.spelled(lexeme)) => {
                self.variables.push((lexeme.start, lexeme.end));
                self.state = State::Close(name, content(self.spelled(lexeme)));
                Ok(())
            }
            (State::Variable(name), Class::Symbol(")")) => error(Code::ArgumentCount, name),
            (State::Variable(_), _) => error(Code::ExpectedVariable, lexeme),
            (State::Close(_, var), Class::Symbol(")")) => {
                self.state = State::Operator;
                self.closed_list = false;
                self.atom(Expression::Degree { var })
            }
            (State::Close(name, _), Class::Symbol(",")) => error(Code::ArgumentCount, name),
            (State::Close(..), _) => error(Code::ExpectedVariable, lexeme),
            (State::List(_), Class::Symbol("[")) => {
                self.state = State::Operand;
                self.nest(Frame::List { base: self.operands.len(), open: lexeme }, lexeme)
            }
            (State::List(_), _) => error(Code::ExpectedList, lexeme),
            (State::Operator, Class::Symbol(symbol @ (")" | "]" | ","))) => self.close(lexeme, symbol),
            (State::Operator, _) if self.spelled(lexeme).eq_ignore_ascii_case("in") => {
                if !self.allows(COMPARISON) {
                    return error(Code::ChainedComparison, lexeme);
                }
                self.reduce(COMPARISON + 1);
                self.state = State::List(lexeme);
                Ok(())
            }
            (State::Operator, Class::Word | Class::Symbol(_)) => {
                let Some((operator, precedence)) = self.operator(lexeme) else { return error(Code::ExpectedOperator, lexeme) };
                if !self.allows(precedence) {
                    return error(if precedence == COMPARISON { Code::ChainedComparison } else { Code::ExpectedOperator }, lexeme);
                }
                self.reduce(if precedence == COMPARISON { COMPARISON + 1 } else { precedence });
                self.closed_list = false;
                self.frames.push(Frame::Binary(operator, precedence));
                self.state = State::Operand;
                Ok(())
            }
            (State::Operator, _) => error(Code::ExpectedOperator, lexeme),
        }
    }

    fn finish(mut self) -> Result<(Expression, Vec<(usize, usize)>), SyntaxError> {
        let end = |code| Err(SyntaxError { code, start: self.text.len(), end: self.text.len() });
        match self.state {
            State::Operator | State::Member(..) => {}
            State::Name(_) | State::Property(_) | State::Port(..) => return end(Code::ExpectedProperty),
            State::Variable(_) | State::Close(..) => return end(Code::ExpectedVariable),
            State::List(_) => return end(Code::ExpectedList),
            State::Operand | State::Signed => return end(Code::ExpectedOperand),
        }
        self.reduce(0);
        match self.frames.last() {
            Some(Frame::Group(open) | Frame::List { open, .. } | Frame::Call { name: open, .. }) => error(Code::UnclosedBracket, *open),
            _ => Ok((self.pop(), self.variables)),
        }
    }
}

/// 📚️ The lexemes of a text within both limits.
pub(crate) fn bounded(text: &str) -> Result<Vec<Lexeme>, SyntaxError> {
    if text.len() > MAXIMUM_BYTES {
        return Err(SyntaxError { code: Code::TooLong, start: MAXIMUM_BYTES, end: text.len() });
    }
    let found: Vec<Lexeme> = lexer::lexemes(text).take(MAXIMUM_TOKENS + 1).collect();
    match found.get(MAXIMUM_TOKENS) {
        Some(excess) => Err(SyntaxError { code: Code::TooManyTokens, start: excess.start, end: text.len() }),
        None => Ok(found),
    }
}

/// 🌳️ The tree of a text and the spans that name a variable.
pub(crate) fn analyse(text: &str) -> Result<(Expression, Vec<(usize, usize)>), SyntaxError> {
    let mut parser = Parser::new(text);
    for lexeme in bounded(text)? {
        parser.feed(lexeme)?;
    }
    parser.finish()
}

/// 📖️ Reads a condition or assignment expression.
pub fn parse(text: &str) -> Result<Expression, SyntaxError> {
    analyse(text).map(|(expression, _)| expression)
}
