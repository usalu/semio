//! 🌿️ The interchange form of the equation expression tree: label-free [`Term`], the shared precedence grammar both
//! markup readers feed, and the sign rule both markup writers follow.

use semio_s_artifact_mathematical_equation_snapshot::standards::v1::subsets::any::schema::snapshot::{EquationExprSnapshot, EquationNode, EquationNodeKind, EquationNodeLabel};

/// 📏️ Deepest tree a reader builds or a writer walks.
pub const MAXIMUM_DEPTH: usize = 64;

/// 🌳️ One expression without node identities.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Term {
    Integer(String),
    Rational(String, String),
    Symbol(String),
    Add(Vec<Term>),
    Mul(Vec<Term>),
    Pow(Box<Term>, Box<Term>),
}

/// 🚫️ Why an expression could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpressionError {
    pub message: String,
}

impl ExpressionError {
    /// 🆕️ An error carrying `message`.
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }
}

impl std::fmt::Display for ExpressionError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ExpressionError {}

/// 🔢️ Whether `text` is a signed decimal integer lexeme.
pub fn is_integer(text: &str) -> bool {
    let digits = text.strip_prefix('-').unwrap_or(text);
    !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
}

impl Term {
    /// 📥️ The label-free form of a persisted node, refusing invalid lexemes and over-deep trees.
    pub fn from_node(node: &EquationNode) -> Result<Term, ExpressionError> {
        Self::from_node_at(node, 0)
    }

    fn from_node_at(node: &EquationNode, depth: usize) -> Result<Term, ExpressionError> {
        if depth > MAXIMUM_DEPTH {
            return Err(ExpressionError::new("expression is nested too deeply"));
        }
        let integer = |lexeme: &String| is_integer(lexeme).then(|| lexeme.clone()).ok_or_else(|| ExpressionError::new(format!("'{lexeme}' is not an integer")));
        let many = |nodes: &[EquationNode]| nodes.iter().map(|child| Self::from_node_at(child, depth + 1)).collect::<Result<Vec<_>, _>>();
        Ok(match &node.kind {
            EquationNodeKind::Integer { lexeme } => Term::Integer(integer(lexeme)?),
            EquationNodeKind::Rational { numer, denom } => Term::Rational(integer(numer)?, integer(denom)?),
            EquationNodeKind::Symbol { name } => Term::Symbol(name.clone()),
            EquationNodeKind::Add { terms } => Term::Add(many(terms)?),
            EquationNodeKind::Mul { factors } => Term::Mul(many(factors)?),
            EquationNodeKind::Pow { base, exponent } => Term::Pow(Box::new(Self::from_node_at(base, depth + 1)?), Box::new(Self::from_node_at(exponent, depth + 1)?)),
        })
    }

    /// 📤️ A persisted expression with fresh labels in preorder.
    pub fn to_snapshot(&self) -> EquationExprSnapshot {
        let mut next_label = 0;
        let expr = self.to_node(&mut next_label);
        EquationExprSnapshot { expr, next_label }
    }

    /// 🌳️ A persisted expression whose root keeps the label `root` and whose other nodes are labelled from `fresh`.
    pub fn to_snapshot_rooted(&self, root: u64, fresh: u64) -> EquationExprSnapshot {
        let mut next_label = fresh.max(root);
        let mut expr = self.to_node(&mut next_label);
        expr.label = EquationNodeLabel(root);
        EquationExprSnapshot { expr, next_label: next_label.max(root + 1) }
    }

    /// 🏷️ A persisted node labelled in preorder from `next_label`.
    pub fn to_node(&self, next_label: &mut u64) -> EquationNode {
        let label = EquationNodeLabel(*next_label);
        *next_label += 1;
        let kind = match self {
            Term::Integer(lexeme) => EquationNodeKind::Integer { lexeme: lexeme.clone() },
            Term::Rational(numer, denom) => EquationNodeKind::Rational { numer: numer.clone(), denom: denom.clone() },
            Term::Symbol(name) => EquationNodeKind::Symbol { name: name.clone() },
            Term::Add(terms) => EquationNodeKind::Add { terms: terms.iter().map(|term| term.to_node(next_label)).collect() },
            Term::Mul(factors) => EquationNodeKind::Mul { factors: factors.iter().map(|factor| factor.to_node(next_label)).collect() },
            Term::Pow(base, exponent) => EquationNodeKind::Pow { base: Box::new(base.to_node(next_label)), exponent: Box::new(exponent.to_node(next_label)) },
        };
        EquationNode { label, kind }
    }

    /// ➖️ Whether this is a number below zero.
    pub fn is_negative_number(&self) -> bool {
        matches!(self, Term::Integer(value) | Term::Rational(value, _) if value.starts_with('-'))
    }

    fn is_number(&self) -> bool {
        matches!(self, Term::Integer(_) | Term::Rational(..))
    }

    fn magnitude(&self) -> Term {
        let strip = |value: &str| value.strip_prefix('-').unwrap_or(value).to_string();
        match self {
            Term::Integer(value) => Term::Integer(strip(value)),
            Term::Rational(numer, denom) => Term::Rational(strip(numer), denom.clone()),
            other => other.clone(),
        }
    }

    /// ➖️ The factor chain that, written after a minus sign, reads back as this term; `None` when it needs no minus sign.
    pub fn negated_chain(&self) -> Option<Vec<Term>> {
        match self {
            term if term.is_negative_number() => Some(vec![term.magnitude()]),
            Term::Mul(factors) => {
                let first = factors.first()?;
                if !first.is_negative_number() {
                    return None;
                }
                if first.magnitude() == Term::Integer("1".into()) && factors.len() > 1 && !factors[1].is_number() {
                    return Some(factors[1..].to_vec());
                }
                let mut chain = factors.clone();
                chain[0] = first.magnitude();
                Some(chain)
            }
            _ => None,
        }
    }
}

/// 🔤️ One token of the shared grammar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Token {
    /// 🔢️ A number literal, which a preceding minus sign negates.
    Number(Term),
    /// 📦️ An already-built operand (symbol, fraction of expressions, power, root).
    Operand(Term),
    Plus,
    Minus,
    Times,
    Divide,
    Open,
    Close,
    Caret,
    Equals,
}

/// 📖️ One parsed expression and whether a trailing `= 0` was dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parsed {
    pub term: Term,
    pub dropped_equals_zero: bool,
}

/// 🧮️ Parses a complete token stream.
pub fn parse_tokens(tokens: &[Token]) -> Result<Parsed, ExpressionError> {
    let mut parser = Parser { tokens, at: 0, depth: 0 };
    let term = parser.expression()?;
    let mut dropped_equals_zero = false;
    if parser.peek() == Some(&Token::Equals) {
        parser.at += 1;
        if parser.expression()? != Term::Integer("0".into()) {
            return Err(ExpressionError::new("only '= 0' can follow an expression; other relations are not supported"));
        }
        dropped_equals_zero = true;
    }
    match parser.peek() {
        None => Ok(Parsed { term, dropped_equals_zero }),
        Some(token) => Err(ExpressionError::new(format!("unexpected {token:?}"))),
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    at: usize,
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn take(&mut self, token: &Token) -> bool {
        let found = self.peek() == Some(token);
        self.at += usize::from(found);
        found
    }

    fn expression(&mut self) -> Result<Term, ExpressionError> {
        self.depth += 1;
        if self.depth > MAXIMUM_DEPTH {
            return Err(ExpressionError::new("expression is nested too deeply"));
        }
        let mut terms = vec![self.signed_chain()?];
        loop {
            if self.take(&Token::Plus) {
                terms.push(self.signed_chain()?);
            } else if self.peek() == Some(&Token::Minus) {
                terms.push(self.signed_chain()?);
            } else {
                break;
            }
        }
        self.depth -= 1;
        Ok(if terms.len() == 1 { terms.remove(0) } else { Term::Add(terms) })
    }

    fn signed_chain(&mut self) -> Result<Term, ExpressionError> {
        let mut minus = 0;
        while self.take(&Token::Minus) {
            minus += 1;
        }
        if minus > MAXIMUM_DEPTH {
            return Err(ExpressionError::new("too many minus signs"));
        }
        let (mut factors, literal) = self.chain()?;
        for round in 0..minus {
            if literal && round == 0 {
                factors[0] = match &factors[0] {
                    Term::Integer(value) => Term::Integer(format!("-{value}")),
                    Term::Rational(numer, denom) => Term::Rational(format!("-{numer}"), denom.clone()),
                    other => other.clone(),
                };
            } else if factors.len() == 1 && factors[0].is_number() && factors[0].is_negative_number() {
                factors = vec![Term::Mul(vec![Term::Integer("-1".into()), factors.remove(0)])];
            } else {
                factors.insert(0, Term::Integer("-1".into()));
            }
        }
        Ok(if factors.len() == 1 { factors.remove(0) } else { Term::Mul(factors) })
    }

    fn chain(&mut self) -> Result<(Vec<Term>, bool), ExpressionError> {
        let literal = matches!(self.peek(), Some(Token::Number(_))) && self.tokens.get(self.at + 1) != Some(&Token::Caret);
        let mut factors = vec![self.power()?];
        loop {
            if self.take(&Token::Times) {
                factors.push(self.power()?);
            } else if self.take(&Token::Divide) {
                let divisor = self.power()?;
                factors.push(Term::Pow(Box::new(divisor), Box::new(Term::Integer("-1".into()))));
            } else if matches!(self.peek(), Some(Token::Number(_) | Token::Operand(_) | Token::Open)) {
                factors.push(self.power()?);
            } else {
                return Ok((factors, literal));
            }
        }
    }

    fn power(&mut self) -> Result<Term, ExpressionError> {
        let base = self.primary()?;
        if !self.take(&Token::Caret) {
            return Ok(base);
        }
        let exponent = self.primary()?;
        if self.peek() == Some(&Token::Caret) {
            return Err(ExpressionError::new("ambiguous repeated exponent; group it with braces or parentheses"));
        }
        Ok(Term::Pow(Box::new(base), Box::new(exponent)))
    }

    fn primary(&mut self) -> Result<Term, ExpressionError> {
        let token = self.peek().cloned();
        self.at += 1;
        match token {
            Some(Token::Number(term) | Token::Operand(term)) => Ok(term),
            Some(Token::Open) => {
                let inner = self.expression()?;
                if !self.take(&Token::Close) {
                    return Err(ExpressionError::new("missing closing parenthesis"));
                }
                Ok(inner)
            }
            Some(token) => Err(ExpressionError::new(format!("expected a number, symbol or parenthesis, found {token:?}"))),
            None => Err(ExpressionError::new("the expression ends too early")),
        }
    }
}

/// ➗️ The operand a fraction of two expressions stands for: a rational for two integers, otherwise a product with a
/// reciprocal.
pub fn fraction(numer: Term, denom: Term) -> Result<Token, ExpressionError> {
    match (&numer, &denom) {
        (_, Term::Integer(value)) if value.trim_start_matches('-').bytes().all(|byte| byte == b'0') => Err(ExpressionError::new("division by zero")),
        (Term::Integer(top), Term::Integer(bottom)) => Ok(Token::Number(Term::Rational(top.clone(), bottom.clone()))),
        _ => {
            let reciprocal = Term::Pow(Box::new(denom), Box::new(Term::Integer("-1".into())));
            Ok(Token::Operand(if numer == Term::Integer("1".into()) { reciprocal } else { Term::Mul(vec![numer, reciprocal]) }))
        }
    }
}

/// 🔢️ A decimal literal as an exact integer or fraction.
pub fn number(text: &str) -> Result<Term, ExpressionError> {
    let (whole, decimals) = text.split_once('.').unwrap_or((text, ""));
    if !is_integer(&format!("{whole}{decimals}")) || whole.starts_with('-') || (text.contains('.') && decimals.is_empty()) {
        return Err(ExpressionError::new(format!("'{text}' is not a number")));
    }
    Ok(if decimals.is_empty() { Term::Integer(whole.to_string()) } else { Term::Rational(format!("{whole}{decimals}").trim_start_matches('0').to_string(), format!("1{}", "0".repeat(decimals.len()))) })
}

/// 🇬️ The Greek letters written by name in both markups.
pub const GREEK: [(&str, char); 34] = [
    ("alpha", 'α'), ("beta", 'β'), ("gamma", 'γ'), ("delta", 'δ'), ("epsilon", 'ε'), ("zeta", 'ζ'), ("eta", 'η'), ("theta", 'θ'), ("iota", 'ι'),
    ("kappa", 'κ'), ("lambda", 'λ'), ("mu", 'μ'), ("nu", 'ν'), ("xi", 'ξ'), ("pi", 'π'), ("rho", 'ρ'), ("sigma", 'σ'), ("tau", 'τ'),
    ("upsilon", 'υ'), ("phi", 'φ'), ("chi", 'χ'), ("psi", 'ψ'), ("omega", 'ω'), ("Gamma", 'Γ'), ("Delta", 'Δ'), ("Theta", 'Θ'),
    ("Lambda", 'Λ'), ("Xi", 'Ξ'), ("Pi", 'Π'), ("Sigma", 'Σ'), ("Upsilon", 'Υ'), ("Phi", 'Φ'), ("Psi", 'Ψ'), ("Omega", 'Ω'),
];

/// 🏷️ A symbol name split into its base and optional subscript, when it can be written in markup.
pub fn symbol_parts(name: &str) -> Result<(&str, Option<&str>), ExpressionError> {
    let (base, subscript) = match name.split_once('_') {
        Some((base, subscript)) => (base, Some(subscript)),
        None => (name, None),
    };
    let word = |text: &str| !text.is_empty() && text.chars().all(char::is_alphanumeric);
    if base.chars().next().is_some_and(char::is_alphabetic) && word(base) && subscript.is_none_or(word) {
        Ok((base, subscript))
    } else {
        Err(ExpressionError::new(format!("symbol name '{name}' cannot be written as mathematics")))
    }
}
