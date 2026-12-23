//! 🧮️ Expressions over matched elements and parameters.
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};

use crate::diagnose::DiagnosticCode;
use crate::model::{Properties, Value};

/// ➖️ Operators with one operand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum UnaryOperator {
    Not,
    Negate,
}

/// ➕️ Operators with two operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    And,
    Or,
}

/// 🌿️ A side-effect free expression tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Literal(Value),
    Parameter(String),
    Property { var: String, property: String },
    Unary { operator: UnaryOperator, operand: Box<Expression> },
    Binary { operator: BinaryOperator, left: Box<Expression>, right: Box<Expression> },
}

#[derive(ToValue, FromValue)]
struct PropertyForm {
    var: String,
    property: String,
}

#[derive(ToValue, FromValue)]
struct UnaryForm {
    operator: UnaryOperator,
    operand: Box<Expression>,
}

#[derive(ToValue, FromValue)]
struct BinaryForm {
    operator: BinaryOperator,
    left: Box<Expression>,
    right: Box<Expression>,
}

impl ToValue for Expression {
    fn to_value(&self) -> DslValue {
        let (key, value) = match self {
            Self::Literal(value) => ("literal", value.to_value()),
            Self::Parameter(name) => ("parameter", name.to_value()),
            Self::Property { var, property } => ("property", PropertyForm { var: var.clone(), property: property.clone() }.to_value()),
            Self::Unary { operator, operand } => ("unary", UnaryForm { operator: *operator, operand: operand.clone() }.to_value()),
            Self::Binary { operator, left, right } => ("binary", BinaryForm { operator: *operator, left: left.clone(), right: right.clone() }.to_value()),
        };
        DslValue::Object(vec![(key.to_string(), value)])
    }
}

impl FromValue for Expression {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let invalid = || ValueError::new(ValueRefusalKind::InvalidValue, "an expression is an object with exactly one form");
        let DslValue::Object(mut fields) = value else { return Err(invalid()) };
        let (Some((key, body)), true) = (fields.pop(), fields.is_empty()) else { return Err(invalid()) };
        Ok(match key.as_str() {
            "literal" => Self::Literal(Value::from_value(body)?),
            "parameter" => Self::Parameter(String::from_value(body)?),
            "property" => PropertyForm::from_value(body).map(|form| Self::Property { var: form.var, property: form.property })?,
            "unary" => UnaryForm::from_value(body).map(|form| Self::Unary { operator: form.operator, operand: form.operand })?,
            "binary" => BinaryForm::from_value(body).map(|form| Self::Binary { operator: form.operator, left: form.left, right: form.right })?,
            _ => return Err(invalid()),
        })
    }
}

/// 🔭️ Reads a property of a matched variable.
pub(crate) type Lookup<'a> = dyn Fn(&str, &str) -> Option<Value> + 'a;

/// 🔢️ Whether a value holds only finite numbers.
pub(crate) fn finite(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.is_finite(),
        Value::Array(items) => items.iter().all(finite),
        Value::Object(members) => members.values().all(finite),
        _ => true,
    }
}

impl Expression {
    /// 🧠️ Evaluates against matched elements and parameter bindings.
    pub(crate) fn evaluate(&self, bindings: &Properties, lookup: &Lookup<'_>) -> Result<Value, DiagnosticCode> {
        let value = match self {
            Self::Literal(value) => value.clone(),
            Self::Parameter(name) => bindings.get(name).cloned().ok_or(DiagnosticCode::UnboundParameter)?,
            Self::Property { var, property } => lookup(var, property).ok_or(DiagnosticCode::PropertyMissing)?,
            Self::Unary { operator, operand } => match (operator, operand.evaluate(bindings, lookup)?) {
                (UnaryOperator::Not, Value::Bool(value)) => Value::Bool(!value),
                (UnaryOperator::Negate, Value::Number(value)) => Value::Number(-value),
                _ => return Err(DiagnosticCode::TypeMismatch),
            },
            Self::Binary { operator, left, right } => {
                use BinaryOperator::{Add, And, Divide, Equal, Greater, GreaterEqual, Less, LessEqual, Modulo, Multiply, NotEqual, Or, Subtract};
                let left = left.evaluate(bindings, lookup)?;
                if matches!((operator, &left), (And, Value::Bool(false)) | (Or, Value::Bool(true))) {
                    return Ok(left);
                }
                let right = right.evaluate(bindings, lookup)?;
                match (operator, left, right) {
                    (Equal, left, right) => Value::Bool(left == right),
                    (NotEqual, left, right) => Value::Bool(left != right),
                    (And | Or, Value::Bool(_), Value::Bool(right)) => Value::Bool(right),
                    (Add, Value::String(left), Value::String(right)) => Value::String(left + &right),
                    (Add, Value::Number(left), Value::Number(right)) => Value::Number(left + right),
                    (Subtract, Value::Number(left), Value::Number(right)) => Value::Number(left - right),
                    (Multiply, Value::Number(left), Value::Number(right)) => Value::Number(left * right),
                    (Divide, Value::Number(left), Value::Number(right)) => Value::Number(left / right),
                    (Modulo, Value::Number(left), Value::Number(right)) => Value::Number(left % right),
                    (Less | LessEqual | Greater | GreaterEqual, left, right) => {
                        let order = match (&left, &right) {
                            (Value::Number(left), Value::Number(right)) => left.partial_cmp(right),
                            (Value::String(left), Value::String(right)) => Some(left.cmp(right)),
                            _ => None,
                        }
                        .ok_or(DiagnosticCode::TypeMismatch)?;
                        Value::Bool(match operator {
                            Less => order.is_lt(),
                            LessEqual => order.is_le(),
                            Greater => order.is_gt(),
                            _ => order.is_ge(),
                        })
                    }
                    _ => return Err(DiagnosticCode::TypeMismatch),
                }
            }
        };
        if finite(&value) { Ok(value) } else { Err(DiagnosticCode::NonFiniteNumber) }
    }

    /// 🌳️ Calls `visit` for this expression and every operand.
    pub(crate) fn walk(&self, visit: &mut dyn FnMut(&Self)) {
        visit(self);
        match self {
            Self::Unary { operand, .. } => operand.walk(visit),
            Self::Binary { left, right, .. } => {
                left.walk(visit);
                right.walk(visit);
            }
            _ => {}
        }
    }
}
