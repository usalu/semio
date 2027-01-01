//! 🧮️ Total, depth-bounded expressions over matched elements and parameters.
use std::cmp::Ordering;
use semio_framework_graph_manifest::{compare_integer_float, compare_integer_lexemes};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};

use crate::model::{Properties, Value};

/// 🪜️ The deepest expression tree the engine accepts.
pub const MAXIMUM_DEPTH: usize = 512;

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

/// 🧰️ The closed set of functions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Function {
    Min,
    Max,
    Abs,
    Floor,
    Ceil,
    Round,
    Sin,
    Cos,
    Length,
    Contains,
    StartsWith,
    EndsWith,
    Coalesce,
}

/// 🌿️ A side-effect free expression tree.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    Literal(Value),
    Parameter(String),
    Property { var: String, property: String },
    PortProperty { var: String, port: String, property: String },
    Degree { var: String },
    Unary { operator: UnaryOperator, operand: Box<Expression> },
    Binary { operator: BinaryOperator, left: Box<Expression>, right: Box<Expression> },
    In { value: Box<Expression>, options: Vec<Expression> },
    Call { function: Function, arguments: Vec<Expression> },
}

/// 🔭️ Reads matched elements; anything absent is null.
pub(crate) trait Elements {
    fn property(&self, var: &str, property: &str) -> Value;
    fn port_property(&self, var: &str, port: &str, property: &str) -> Value;
    fn degree(&self, var: &str) -> Value;
}

/// 🔢️ Whether a value holds only finite numbers.
pub(crate) fn finite(value: &Value) -> bool {
    match value {
        Value::Number(number) => number.is_finite(),
        Value::Integer(lexeme) => compare_integer_lexemes(lexeme, lexeme).is_some(),
        Value::Array(items) => items.iter().all(finite),
        Value::Object(members) => members.values().all(finite),
        _ => true,
    }
}

fn number(value: f64) -> Value {
    if value.is_finite() { Value::Number(value) } else { Value::Null }
}

fn arithmetic(operator: BinaryOperator, left: f64, right: f64) -> Value {
    number(match operator {
        BinaryOperator::Add => left + right,
        BinaryOperator::Subtract => left - right,
        BinaryOperator::Multiply => left * right,
        BinaryOperator::Divide => left / right,
        _ => left % right,
    })
}

fn numeric_order(left: &Value, right: &Value) -> Option<Ordering> {
    match (left, right) {
        (Value::Number(a), Value::Number(b)) => a.partial_cmp(b),
        (Value::Integer(a), Value::Integer(b)) => compare_integer_lexemes(a, b),
        (Value::Integer(a), Value::Number(b)) => compare_integer_float(a, *b),
        (Value::Number(a), Value::Integer(b)) => compare_integer_float(b, *a).map(Ordering::reverse),
        _ => None,
    }
}

fn equal_value(left: &Value, right: &Value) -> bool {
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        match (left, right) {
            (Value::Array(a), Value::Array(b)) if a.len() == b.len() => pending.extend(a.iter().zip(b)),
            (Value::Object(a), Value::Object(b)) if a.len() == b.len() => {
                for ((left_key, left), (right_key, right)) in a.iter().zip(b) {
                    if left_key != right_key { return false; }
                    pending.push((left, right));
                }
            }
            (Value::Integer(_) | Value::Number(_), Value::Integer(_) | Value::Number(_)) => {
                if numeric_order(left, right) != Some(Ordering::Equal) { return false; }
            }
            _ if left == right => {}
            _ => return false,
        }
    }
    true
}

fn exact_float(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => Some(*number),
        Value::Integer(lexeme) => lexeme.parse::<f64>().ok().filter(|number| compare_integer_float(lexeme, *number) == Some(Ordering::Equal)),
        _ => None,
    }
}

fn bounded_integer(value: &Value) -> Option<(bool, u128)> {
    match value {
        Value::Integer(lexeme) => Some((lexeme.starts_with('-'), lexeme.trim_start_matches(['+', '-']).parse().ok()?)),
        Value::Number(number) if number.fract() == 0.0 && number.abs() < u128::MAX as f64 => {
            Some((number.is_sign_negative(), number.abs() as u128))
        }
        _ => None,
    }
}

fn integer_value(negative: bool, magnitude: u128) -> Value {
    Value::Integer(if negative && magnitude != 0 { format!("-{magnitude}") } else { magnitude.to_string() })
}

fn integer_sum(left_negative: bool, left: u128, right_negative: bool, right: u128) -> Option<Value> {
    if left_negative == right_negative {
        left.checked_add(right).map(|total| integer_value(left_negative, total))
    } else if left >= right {
        Some(integer_value(left_negative, left - right))
    } else {
        Some(integer_value(right_negative, right - left))
    }
}

fn arithmetic_value(operator: BinaryOperator, left: &Value, right: &Value) -> Value {
    use BinaryOperator::{Add, Divide, Modulo, Multiply, Subtract};
    let decimal = || exact_float(left).zip(exact_float(right)).map_or(Value::Null, |(left, right)| arithmetic(operator, left, right));
    if matches!(left, Value::Integer(_)) || matches!(right, Value::Integer(_)) {
        if let (Some((a_negative, a)), Some((b_negative, b))) = (bounded_integer(left), bounded_integer(right)) {
            let negative = a_negative != b_negative;
            return match operator {
                Add => integer_sum(a_negative, a, b_negative, b),
                Subtract => integer_sum(a_negative, a, !b_negative, b),
                Multiply => a.checked_mul(b).map(|result| integer_value(negative, result)),
                Modulo => a.checked_rem(b).map(|result| integer_value(a_negative, result)),
                Divide if a.checked_rem(b).is_some_and(|remainder| remainder != 0) => return decimal(),
                Divide => a.checked_div(b).map(|result| integer_value(negative, result)),
                _ => None,
            }.unwrap_or_default();
        }
        if !matches!(left, Value::Number(number) if number.fract() != 0.0)
            && !matches!(right, Value::Number(number) if number.fract() != 0.0) {
            return Value::Null;
        }
    }
    decimal()
}

fn negate(value: &Value) -> Value {
    match value {
        Value::Integer(lexeme) => {
            if let Some(magnitude) = lexeme.strip_prefix('-') {
                Value::integer(magnitude).unwrap_or_default()
            } else {
                Value::integer(&format!("-{}", lexeme.strip_prefix('+').unwrap_or(lexeme))).unwrap_or_default()
            }
        }
        Value::Number(value) => number(-value),
        _ => Value::Null,
    }
}

fn extremum(values: &[Value], max: bool) -> Value {
    let Some((first, rest)) = values.split_first() else { return Value::Null; };
    if numeric_order(first, first).is_none() { return Value::Null; }
    let mut best = first;
    for value in rest {
        let Some(order) = numeric_order(value, best) else { return Value::Null; };
        if (max && order.is_gt()) || (!max && order.is_lt()) { best = value; }
    }
    best.clone()
}

fn apply(function: Function, values: &[Value]) -> Value {
    use Function::{Abs, Ceil, Coalesce, Contains, Cos, EndsWith, Floor, Length, Max, Min, Round, Sin, StartsWith};
    match (function, values) {
        (Coalesce, _) => values.iter().find(|value| **value != Value::Null).cloned().unwrap_or_default(),
        (Min, _) => extremum(values, false),
        (Max, _) => extremum(values, true),
        (Abs, [Value::Integer(value)]) => Value::integer(value.trim_start_matches(['+', '-'])).unwrap_or_default(),
        (Floor | Ceil | Round, [value @ Value::Integer(_)]) => value.clone(),
        (Abs, [Value::Number(value)]) => number(value.abs()),
        (Floor, [Value::Number(value)]) => number(value.floor()),
        (Ceil, [Value::Number(value)]) => number(value.ceil()),
        (Round, [Value::Number(value)]) => number(value.round()),
        (Sin, [value]) => exact_float(value).map_or(Value::Null, |value| number(value.sin())),
        (Cos, [value]) => exact_float(value).map_or(Value::Null, |value| number(value.cos())),
        (Length, [Value::String(text)]) => number(text.chars().count() as f64),
        (Length, [Value::Array(items)]) => number(items.len() as f64),
        (Length, [Value::Bytes(bytes)]) => number(bytes.len() as f64),
        (Contains, [Value::Array(items), wanted]) => Value::Bool(items.iter().any(|item| equal_value(item, wanted))),
        (Contains, [Value::String(text), Value::String(part)]) => Value::Bool(text.contains(part.as_str())),
        (StartsWith, [Value::String(text), Value::String(part)]) => Value::Bool(text.starts_with(part.as_str())),
        (EndsWith, [Value::String(text), Value::String(part)]) => Value::Bool(text.ends_with(part.as_str())),
        _ => Value::Null,
    }
}

impl Expression {
    /// 🧒️ Direct operands.
    fn operands(&self) -> Vec<&Self> {
        match self {
            Self::Unary { operand, .. } => vec![operand],
            Self::Binary { left, right, .. } => vec![left, right],
            Self::In { value, options } => std::iter::once(&**value).chain(options).collect(),
            Self::Call { arguments, .. } => arguments.iter().collect(),
            _ => Vec::new(),
        }
    }

    /// 🌳️ Calls `visit` for this expression and every operand.
    pub(crate) fn walk(&self, visit: &mut dyn FnMut(&Self)) {
        let mut open = vec![self];
        while let Some(next) = open.pop() {
            visit(next);
            open.extend(next.operands().into_iter().rev());
        }
    }

    /// 📐️ Height of the tree, a leaf counting one.
    #[must_use]
    pub fn depth(&self) -> usize {
        let (mut open, mut deepest) = (vec![(self, 1)], 0);
        while let Some((next, depth)) = open.pop() {
            deepest = deepest.max(depth);
            open.extend(next.operands().into_iter().map(|operand| (operand, depth + 1)));
        }
        deepest
    }

    /// 🧠️ Evaluates; never fails. Callers refuse trees deeper than [`MAXIMUM_DEPTH`] beforehand.
    pub(crate) fn evaluate(&self, bindings: &Properties, elements: &dyn Elements) -> Value {
        let value = |expression: &Self| expression.evaluate(bindings, elements);
        match self {
            Self::Literal(literal) => literal.clone(),
            Self::Parameter(name) => bindings.get(name).cloned().unwrap_or_default(),
            Self::Property { var, property } => elements.property(var, property),
            Self::PortProperty { var, port, property } => elements.port_property(var, port, property),
            Self::Degree { var } => elements.degree(var),
            Self::Unary { operator: UnaryOperator::Not, operand } => Value::Bool(value(operand) != Value::Bool(true)),
            Self::Unary { operator: UnaryOperator::Negate, operand } => negate(&value(operand)),
            Self::Binary { operator, left, right } => {
                use BinaryOperator::{Add, And, Equal, Greater, GreaterEqual, Less, LessEqual, NotEqual, Or};
                let (left, right) = (value(left), value(right));
                match operator {
                    Equal => Value::Bool(equal_value(&left, &right)),
                    NotEqual => Value::Bool(!equal_value(&left, &right)),
                    And => Value::Bool(left == Value::Bool(true) && right == Value::Bool(true)),
                    Or => Value::Bool(left == Value::Bool(true) || right == Value::Bool(true)),
                    Less | LessEqual | Greater | GreaterEqual => {
                        let order = match (&left, &right) {
                            (Value::String(left), Value::String(right)) => Some(left.cmp(right)),
                            _ => numeric_order(&left, &right),
                        };
                        Value::Bool(order.is_some_and(|order| match operator {
                            Less => order.is_lt(),
                            LessEqual => order.is_le(),
                            Greater => order.is_gt(),
                            _ => order.is_ge(),
                        }))
                    }
                    _ => match (left, right) {
                        (Value::String(left), Value::String(right)) if *operator == Add => Value::String(left + &right),
                        (left, right) => arithmetic_value(*operator, &left, &right),
                    },
                }
            }
            Self::In { value: wanted, options } => {
                let wanted = value(wanted);
                Value::Bool(options.iter().any(|option| equal_value(&value(option), &wanted)))
            }
            Self::Call { function, arguments } => apply(*function, &arguments.iter().map(value).collect::<Vec<_>>()),
        }
    }
}

#[derive(ToValue, FromValue)]
struct PropertyForm {
    var: String,
    property: String,
}

#[derive(ToValue, FromValue)]
struct PortForm {
    var: String,
    port: String,
    property: String,
}

#[derive(ToValue, FromValue)]
struct DegreeForm {
    var: String,
}

fn object(members: Vec<(&str, DslValue)>) -> DslValue {
    DslValue::Object(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

impl ToValue for Expression {
    fn to_value(&self) -> DslValue {
        let list = |items: &[Self]| DslValue::Array(items.iter().map(ToValue::to_value).collect());
        let (key, body) = match self {
            Self::Literal(value) => ("literal", value.to_value()),
            Self::Parameter(name) => ("parameter", name.to_value()),
            Self::Property { var, property } => ("property", PropertyForm { var: var.clone(), property: property.clone() }.to_value()),
            Self::PortProperty { var, port, property } => ("port", PortForm { var: var.clone(), port: port.clone(), property: property.clone() }.to_value()),
            Self::Degree { var } => ("degree", DegreeForm { var: var.clone() }.to_value()),
            Self::Unary { operator, operand } => ("unary", object(vec![("operator", operator.to_value()), ("operand", operand.to_value())])),
            Self::Binary { operator, left, right } => ("binary", object(vec![("operator", operator.to_value()), ("left", left.to_value()), ("right", right.to_value())])),
            Self::In { value, options } => ("in", object(vec![("value", value.to_value()), ("options", list(options))])),
            Self::Call { function, arguments } => ("call", object(vec![("function", function.to_value()), ("arguments", list(arguments))])),
        };
        object(vec![(key, body)])
    }
}

fn invalid() -> ValueError {
    ValueError::new(ValueRefusalKind::InvalidValue, "an expression is an object with exactly one known form, at most 512 deep")
}

fn members(value: DslValue) -> Result<Vec<(String, DslValue)>, ValueError> {
    match value {
        DslValue::Object(members) => Ok(members),
        _ => Err(invalid()),
    }
}

fn take(members: &mut Vec<(String, DslValue)>, key: &str) -> Result<DslValue, ValueError> {
    let found = members.iter().position(|(name, _)| name == key).ok_or_else(invalid)?;
    Ok(members.swap_remove(found).1)
}

fn decode(value: DslValue, depth: usize) -> Result<Expression, ValueError> {
    let mut outer = members(value)?;
    let (Some((key, body)), true, true) = (outer.pop(), outer.is_empty(), depth <= MAXIMUM_DEPTH) else { return Err(invalid()) };
    let child = |value: DslValue| decode(value, depth + 1).map(Box::new);
    let list = |value: DslValue| match value {
        DslValue::Array(items) => items.into_iter().map(|item| decode(item, depth + 1)).collect::<Result<Vec<_>, _>>(),
        _ => Err(invalid()),
    };
    Ok(match key.as_str() {
        "literal" => Expression::Literal(Value::from_value(body)?),
        "parameter" => Expression::Parameter(String::from_value(body)?),
        "property" => PropertyForm::from_value(body).map(|form| Expression::Property { var: form.var, property: form.property })?,
        "port" => PortForm::from_value(body).map(|form| Expression::PortProperty { var: form.var, port: form.port, property: form.property })?,
        "degree" => DegreeForm::from_value(body).map(|form| Expression::Degree { var: form.var })?,
        "unary" => {
            let mut body = members(body)?;
            Expression::Unary { operator: UnaryOperator::from_value(take(&mut body, "operator")?)?, operand: child(take(&mut body, "operand")?)? }
        }
        "binary" => {
            let mut body = members(body)?;
            let operator = BinaryOperator::from_value(take(&mut body, "operator")?)?;
            Expression::Binary { operator, left: child(take(&mut body, "left")?)?, right: child(take(&mut body, "right")?)? }
        }
        "in" => {
            let mut body = members(body)?;
            Expression::In { value: child(take(&mut body, "value")?)?, options: list(take(&mut body, "options")?)? }
        }
        "call" => {
            let mut body = members(body)?;
            Expression::Call { function: Function::from_value(take(&mut body, "function")?)?, arguments: list(take(&mut body, "arguments")?)? }
        }
        _ => return Err(invalid()),
    })
}

impl FromValue for Expression {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        decode(value, 1)
    }
}
