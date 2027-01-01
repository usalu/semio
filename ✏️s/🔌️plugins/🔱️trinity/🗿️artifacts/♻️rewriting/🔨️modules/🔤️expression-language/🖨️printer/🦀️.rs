//! 🖨️ Canonical text with only the brackets the tree needs.
use semio_s_trinity_port_graph_rewriting::{Expression, PropertyValue, UnaryOperator};

use crate::lexer::{keyword, plain};
use crate::parser::{BINARY, COMPARISON, DEGREE, FUNCTIONS, NEGATE, NOT};

/// 🔩️ A pending piece of output.
enum Piece<'a> {
    Fixed(&'static str),
    Owned(String),
    Node(&'a Expression, u8),
    Literal(&'a PropertyValue),
}

/// 🚫️ A literal that cannot be represented in the expression language.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrintError {
    NonFiniteNumber,
    Integer,
    Bytes,
    Reference,
    Array,
    Object,
}

/// 🪧️ A name with backticks when it is not plain or, as a variable, reserved.
pub(crate) fn name(name: &str, variable: bool) -> String {
    if plain(name) && !(variable && keyword(name)) {
        name.to_string()
    } else {
        format!("`{}`", name.replace('`', "``"))
    }
}

fn number(number: f64) -> String {
    if number != 0.0 && !(1e-6..1e21).contains(&number.abs()) {
        format!("{number:e}")
    } else if number.abs() > 9007199254740991.0 && number.fract() == 0.0 {
        format!("{number}.0")
    } else {
        number.to_string()
    }
}

fn quote(text: &str) -> String {
    let mark = if text.matches('\'').count() > text.matches('"').count() { '"' } else { '\'' };
    let mut quoted = String::from(mark);
    for character in text.chars() {
        match character {
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\\' => quoted.push_str("\\\\"),
            other => {
                if other == mark {
                    quoted.push('\\');
                }
                quoted.push(other);
            }
        }
    }
    quoted.push(mark);
    quoted
}

fn precedence(expression: &Expression) -> u8 {
    match expression {
        Expression::Binary { operator, .. } => BINARY.iter().find(|(_, other, _)| other == operator).map_or(0, |entry| entry.2),
        Expression::Unary { operator: UnaryOperator::Not, .. } => NOT,
        Expression::Unary { operator: UnaryOperator::Negate, .. } => NEGATE,
        Expression::In { .. } => COMPARISON,
        _ => NEGATE + 1,
    }
}

fn list<'a>(items: &'a [Expression], close: &'static str, pieces: &mut Vec<Piece<'a>>) {
    pieces.push(Piece::Fixed(close));
    for (index, item) in items.iter().enumerate().rev() {
        pieces.push(Piece::Node(item, 0));
        if index > 0 {
            pieces.push(Piece::Fixed(", "));
        }
    }
}

/// 🧾️ Pushes the parts of a node in reverse, so they pop in reading order.
fn expand<'a>(expression: &'a Expression, pieces: &mut Vec<Piece<'a>>) {
    match expression {
        Expression::Literal(value) => pieces.push(Piece::Literal(value)),
        Expression::Parameter(parameter) => pieces.push(Piece::Owned(format!("${}", name(parameter, false)))),
        Expression::Property { var, property } => pieces.push(Piece::Owned(format!("{}.{}", name(var, true), name(property, false)))),
        Expression::PortProperty { var, port, property } => pieces.push(Piece::Owned(format!("{}.{}.{}", name(var, true), name(port, false), name(property, false)))),
        Expression::Degree { var } => pieces.push(Piece::Owned(format!("{DEGREE}({})", name(var, true)))),
        Expression::Unary { operator: UnaryOperator::Not, operand } => {
            pieces.push(Piece::Node(operand, NOT));
            pieces.push(Piece::Fixed("not "));
        }
        Expression::Unary { operator: UnaryOperator::Negate, operand } => {
            let folds = matches!(&**operand, Expression::Literal(PropertyValue::Number(value)) if value.is_sign_positive()) || matches!(&**operand, Expression::Literal(PropertyValue::Integer(value)) if !value.starts_with('-'));
            pieces.push(Piece::Node(operand, if folds { u8::MAX } else { NEGATE }));
            pieces.push(Piece::Fixed("-"));
        }
        Expression::Binary { operator, left, right } => {
            let level = precedence(expression);
            let spelling = BINARY.iter().find(|(_, other, _)| other == operator).map_or("", |entry| entry.0);
            pieces.push(Piece::Node(right, level + 1));
            pieces.push(Piece::Owned(format!(" {spelling} ")));
            pieces.push(Piece::Node(left, level + u8::from(level == COMPARISON)));
        }
        Expression::In { value, options } => {
            list(options, "]", pieces);
            pieces.push(Piece::Fixed(" in ["));
            pieces.push(Piece::Node(value, COMPARISON + 1));
        }
        Expression::Call { function, arguments } => {
            list(arguments, ")", pieces);
            pieces.push(Piece::Owned(format!("{}(", FUNCTIONS.iter().find(|entry| entry.1 == *function).map_or("", |entry| entry.0))));
        }
    }
}

/// 🖋️ The canonical text; `parse` reads it back to the same tree when the tree came from text and the result is within the limits.
pub fn print(expression: &Expression) -> Result<String, PrintError> {
    let mut text = String::new();
    let mut pieces = vec![Piece::Node(expression, 0)];
    while let Some(piece) = pieces.pop() {
        match piece {
            Piece::Fixed(part) => text.push_str(part),
            Piece::Owned(part) => text.push_str(&part),
            Piece::Node(node, minimum) if precedence(node) < minimum => {
                text.push('(');
                pieces.push(Piece::Fixed(")"));
                pieces.push(Piece::Node(node, 0));
            }
            Piece::Node(node, _) => expand(node, &mut pieces),
            Piece::Literal(PropertyValue::Null) => text.push_str("null"),
            Piece::Literal(PropertyValue::Bool(value)) => text.push_str(if *value { "true" } else { "false" }),
            Piece::Literal(PropertyValue::Number(value)) if value.is_finite() => text.push_str(&number(*value)),
            Piece::Literal(PropertyValue::Number(_)) => return Err(PrintError::NonFiniteNumber),
            Piece::Literal(PropertyValue::Integer(value)) => {
                let digits = value.strip_prefix('-').unwrap_or(value);
                if digits.starts_with('0') || digits.len() < 16 || digits.len() == 16 && digits <= "9007199254740991" || PropertyValue::integer(value).as_ref() != Some(&PropertyValue::Integer(value.clone())) {
                    return Err(PrintError::Integer);
                }
                text.push_str(value);
            }
            Piece::Literal(PropertyValue::Bytes(_)) => return Err(PrintError::Bytes),
            Piece::Literal(PropertyValue::Ref(_)) => return Err(PrintError::Reference),
            Piece::Literal(PropertyValue::String(value)) => text.push_str(&quote(value)),
            Piece::Literal(PropertyValue::Array(_)) => return Err(PrintError::Array),
            Piece::Literal(PropertyValue::Object(_)) => return Err(PrintError::Object),
        }
    }
    Ok(text)
}
