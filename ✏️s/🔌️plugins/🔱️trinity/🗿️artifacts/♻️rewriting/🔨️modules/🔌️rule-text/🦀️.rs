//! 🔌️ The one seam to the text of conditions and assignment expressions. Until the crate
//! `semio-s-trinity-rewriting-expression` exists it reads the subset of that language the Jack parser and lexer cover:
//! `=`, `!=`, `and`, `or`, literals and `$name`.

use semio_framework_graph_manifest::PropertyValue;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::ast::{Clause, Expr};
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::language_service::parse as parse_query;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::lexer::{lex_spanned, Token};
use semio_s_trinity_port_graph_rewriting::{BinaryOperator, Expression};

/// 🏷️ Marks a string literal that stands for a `$parameter`.
const PARAMETER_MARK: char = '\u{1}';

/// 💲️ Writes every `$name` outside a string literal as a marked literal.
fn mark_parameters(text: &str) -> String {
    let mut marked = String::with_capacity(text.len());
    let mut characters = text.chars().peekable();
    let mut quote = None;
    while let Some(character) = characters.next() {
        match quote {
            Some(open) => {
                marked.push(character);
                if open == '"' && character == '\\' {
                    marked.extend(characters.next());
                } else if character == open {
                    quote = None;
                }
            }
            None if character == '$' && characters.peek().is_some_and(|next| next.is_ascii_alphabetic() || *next == '_') => {
                marked.push_str("\"\\u0001");
                while let Some(next) = characters.next_if(|next| next.is_ascii_alphanumeric() || *next == '_') {
                    marked.push(next);
                }
                marked.push('"');
            }
            None => {
                quote = matches!(character, '"' | '\'').then_some(character);
                marked.push(character);
            }
        }
    }
    marked
}

fn operand(value: &PropertyValue) -> Expression {
    match value {
        PropertyValue::String(text) if text.starts_with(PARAMETER_MARK) => Expression::Parameter(text[PARAMETER_MARK.len_utf8()..].to_string()),
        value => Expression::Literal(value.clone()),
    }
}

fn binary(operator: BinaryOperator, left: Expression, right: Expression) -> Expression {
    Expression::Binary { operator, left: Box::new(left), right: Box::new(right) }
}

fn predicate(expression: &Expr) -> Expression {
    let compare = |operator, var: &String, property: &String, value| binary(operator, Expression::Property { var: var.clone(), property: property.clone() }, operand(value));
    match expression {
        Expr::Eq { var, prop, value } => compare(BinaryOperator::Equal, var, prop, value),
        Expr::Ne { var, prop, value } => compare(BinaryOperator::NotEqual, var, prop, value),
        Expr::And(left, right) => binary(BinaryOperator::And, predicate(left), predicate(right)),
        Expr::Or(left, right) => binary(BinaryOperator::Or, predicate(left), predicate(right)),
    }
}

/// 🔍️ Parses a condition or an assignment expression; the error is the parser's message.
pub fn parse(text: &str) -> Result<Expression, String> {
    let marked = mark_parameters(text);
    if let Ok([Clause::Set(assignments)]) = parse_query(&format!("SET _.value = {marked}")).as_ref().map(|query| query.clauses.as_slice()) {
        if let [assignment] = assignments.as_slice() {
            return Ok(operand(&assignment.value));
        }
    }
    match parse_query(&format!("WHERE {marked}"))?.clauses.as_slice() {
        [Clause::Where(expression)] => Ok(predicate(expression)),
        _ => Err("a single expression is expected".to_string()),
    }
}

/// 🔁️ Text with every `from.property` reference renamed to `to.property`; strings and `$parameters` stay.
pub fn rename(text: &str, from: &str, to: &str) -> String {
    let tokens = lex_spanned(text, true).unwrap_or_default();
    let mut renamed = String::new();
    let mut copied = 0;
    for (at, pair) in tokens.windows(2).enumerate() {
        let parameter = at > 0 && matches!(&tokens[at - 1].token, Token::Ident(sign) if sign == "$");
        if !parameter && pair[1].token == Token::Dot && matches!(&pair[0].token, Token::Ident(name) if name == from) {
            renamed.push_str(&text[copied..pair[0].start]);
            renamed.push_str(to);
            copied = pair[0].end;
        }
    }
    renamed.push_str(&text[copied..]);
    renamed
}
