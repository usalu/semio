//! 📜️ Subject adapter of the expression case: the expression crate parses, prints, infers, evaluates and resolves every committed fixture row, projecting what the Python oracle in `🐍️.py` projects.
//!
//! Numeric magnitudes are projected rounded to twelve significant digits, the same rounding the oracle applies, so the comparison stays exact where the two engines differ by floating point noise only.
//!
//! @see ./🥒️.feature
//! @see ./🐍️.py

use semio_repo_test_host::Adapter;

#[cfg(feature = "sut")]
mod subject {
    use semio_framework_expression::{evaluate, evaluate_all_declared, infer, parse, print, BinaryOp, CompareOp, ErrorKind, Expr, ExprError, Function, Kind, UnaryOp, Value};
    use semio_framework_expression::tree::{AngleUnit, AreaUnit, LengthUnit, VolumeUnit};
    use semio_repo_test_host::{Context, Json, Outcome};
    use std::collections::BTreeMap;

    fn field<'a>(value: &'a Json, key: &str) -> Result<&'a Json, String> {
        value.get(key).ok_or_else(|| format!("member {key} is missing"))
    }

    fn text<'a>(value: &'a Json, key: &str) -> Result<&'a str, String> {
        match field(value, key)? {
            Json::String(text) => Ok(text),
            other => Err(format!("member {key} is not text: {other:?}")),
        }
    }

    fn number(value: &Json, key: &str) -> Result<f64, String> {
        match field(value, key)? {
            Json::Number(number) => Ok(*number),
            other => Err(format!("member {key} is not a number: {other:?}")),
        }
    }

    fn members<'a>(value: &'a Json, key: &str) -> Result<&'a [(String, Json)], String> {
        match field(value, key)? {
            Json::Object(entries) => Ok(entries),
            other => Err(format!("member {key} is not an object: {other:?}")),
        }
    }

    fn rows(ctx: &Context<'_>, domain: &str, group: &str) -> Result<Vec<Json>, String> {
        let document = ctx.input_json(&format!("shared://{domain}/🔣️.json"))?;
        match field(&document, group)? {
            Json::Array(items) => Ok(items.clone()),
            other => Err(format!("{domain} {group} is not an array: {other:?}")),
        }
    }

    fn keyed(rows: &[Json], answer: impl Fn(&Json) -> Result<Json, String>) -> Result<Outcome, String> {
        let mut projection = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            projection.push((format!("{index}:{}", text(row, "name")?), answer(row)?));
        }
        Ok(Outcome::projection(Json::Object(projection)))
    }

    fn object(entries: Vec<(&str, Json)>) -> Json {
        Json::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
    }

    fn word(value: &str) -> Json {
        Json::String(value.to_string())
    }

    fn rounded(value: f64) -> f64 {
        format!("{value:.11e}").parse().unwrap_or(value)
    }

    fn unary_name(op: UnaryOp) -> &'static str {
        match op {
            UnaryOp::Negate => "negate",
            UnaryOp::Not => "not",
        }
    }

    fn binary_name(op: BinaryOp) -> &'static str {
        match op {
            BinaryOp::Add => "add",
            BinaryOp::Subtract => "subtract",
            BinaryOp::Multiply => "multiply",
            BinaryOp::Divide => "divide",
            BinaryOp::Power => "power",
            BinaryOp::Min => "min",
            BinaryOp::Max => "max",
        }
    }

    fn compare_name(op: CompareOp) -> &'static str {
        match op {
            CompareOp::Equal => "equal",
            CompareOp::NotEqual => "not-equal",
            CompareOp::Less => "less",
            CompareOp::LessEqual => "less-equal",
            CompareOp::Greater => "greater",
            CompareOp::GreaterEqual => "greater-equal",
        }
    }

    fn quantity(op: &str, value: f64, unit: &str) -> Json {
        object(vec![("op", word(op)), ("value", Json::Number(value)), ("unit", word(unit))])
    }

    fn encode(expr: &Expr) -> Json {
        match expr {
            Expr::Number(value) => object(vec![("op", word("number")), ("value", Json::Number(*value))]),
            Expr::Length(value, unit) => quantity("length", *value, LengthUnit::symbol(*unit)),
            Expr::Angle(value, unit) => quantity("angle", *value, AngleUnit::symbol(*unit)),
            Expr::Area(value, unit) => quantity("area", *value, AreaUnit::symbol(*unit)),
            Expr::Volume(value, unit) => quantity("volume", *value, VolumeUnit::symbol(*unit)),
            Expr::Bool(value) => object(vec![("op", word("bool")), ("value", Json::Bool(*value))]),
            Expr::Text(value) => object(vec![("op", word("text")), ("value", word(value))]),
            Expr::Param(name) => object(vec![("op", word("param")), ("name", word(name))]),
            Expr::Unary(op, operand) => object(vec![("op", word("unary")), ("operator", word(unary_name(*op))), ("operand", encode(operand))]),
            Expr::Binary(op, left, right) => object(vec![("op", word("binary")), ("operator", word(binary_name(*op))), ("left", encode(left)), ("right", encode(right))]),
            Expr::Compare(op, left, right) => object(vec![("op", word("compare")), ("operator", word(compare_name(*op))), ("left", encode(left)), ("right", encode(right))]),
            Expr::And(left, right) => object(vec![("op", word("and")), ("left", encode(left)), ("right", encode(right))]),
            Expr::Or(left, right) => object(vec![("op", word("or")), ("left", encode(left)), ("right", encode(right))]),
            Expr::If(condition, then, otherwise) => object(vec![("op", word("if")), ("condition", encode(condition)), ("then", encode(then)), ("otherwise", encode(otherwise))]),
            Expr::Call(function, arguments) => object(vec![("op", word("call")), ("function", word(Function::name(*function))), ("arguments", Json::Array(arguments.iter().map(encode).collect()))]),
        }
    }

    fn value_json(value: &Value) -> Json {
        match value {
            Value::Bool(flag) => object(vec![("kind", word("bool")), ("value", Json::Bool(*flag))]),
            Value::Text(content) => object(vec![("kind", word("text")), ("value", word(content))]),
            other => object(vec![("kind", word(other.kind().name())), ("value", Json::Number(rounded(other.magnitude().unwrap_or(f64::NAN))))]),
        }
    }

    fn value_of(row: &Json) -> Result<Value, String> {
        let name = text(row, "kind")?;
        match Kind::from_name(name).ok_or_else(|| format!("unknown kind {name}"))? {
            Kind::Bool => Ok(Value::Bool(matches!(field(row, "value")?, Json::Bool(true)))),
            Kind::Text => Ok(Value::Text(text(row, "value")?.to_string())),
            kind => Value::of_kind(kind, number(row, "value")?).ok_or_else(|| format!("kind {name} has no magnitude")),
        }
    }

    fn error_json(error: &ExprError) -> Json {
        let code = word(error.code());
        match &error.kind {
            ErrorKind::Cycle { members } => object(vec![("code", code), ("members", Json::Array(members.iter().map(|member| word(member)).collect()))]),
            ErrorKind::FailedDependency { name } => object(vec![("code", code), ("name", word(name))]),
            ErrorKind::UnknownOverride => object(vec![("code", code)]),
            ErrorKind::DeclaredKind { declared, found } => object(vec![("code", code), ("declared", word(declared.name())), ("found", word(found.name()))]),
            _ => object(vec![("code", code), ("path", Json::Array(error.path.iter().map(|step| Json::Number(*step as f64)).collect()))]),
        }
    }

    fn failure(error: &ExprError) -> Json {
        object(vec![("error", error_json(error))])
    }

    fn parsed(source: &str) -> Result<Expr, String> {
        parse(source).map_err(|error| format!("{source}: {}", error.code()))
    }

    fn kind_table(row: &Json, key: &str) -> Result<BTreeMap<String, Kind>, String> {
        members(row, key)?.iter().map(|(name, kind)| match kind {
            Json::String(kind) => Kind::from_name(kind).map(|kind| (name.clone(), kind)).ok_or_else(|| format!("unknown kind {kind}")),
            other => Err(format!("kind of {name} is not text: {other:?}")),
        }).collect()
    }

    fn formulas(row: &Json, key: &str) -> Result<BTreeMap<String, Expr>, String> {
        members(row, key)?.iter().map(|(name, entry)| parsed(text(entry, "source")?).map(|expr| (name.clone(), expr))).collect()
    }

    pub fn syntax_trees(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "🔤️syntax", "cases")?, |row| Ok(encode(&parsed(text(row, "source")?)?)))
    }

    pub fn canonical_text(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "🔤️syntax", "cases")?, |row| {
            let tree = parsed(text(row, "source")?)?;
            let canonical = print(&tree);
            let again = parse(&canonical).ok();
            let stable = again.as_ref().map(|expr| print(expr) == canonical).unwrap_or(false);
            Ok(object(vec![("matchesCommitted", Json::Bool(canonical == text(row, "canonical")?)), ("reparsesToSameTree", Json::Bool(again.as_ref() == Some(&tree))), ("printIsStable", Json::Bool(stable))]))
        })
    }

    pub fn syntax_errors(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "🔤️syntax", "errors")?, |row| match parse(text(row, "source")?) {
            Ok(_) => Err(format!("{} parsed but must fail", text(row, "name")?)),
            Err(error) => Ok(object(vec![("code", word(error.code())), ("start", Json::Number(error.span.start as f64)), ("end", Json::Number(error.span.end as f64))])),
        })
    }

    pub fn kinds(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "📏️kinds", "cases")?, |row| {
            let params = kind_table(row, "params")?;
            Ok(match infer(&parsed(text(row, "source")?)?, &params) {
                Ok(kind) => object(vec![("kind", word(kind.name()))]),
                Err(error) => failure(&error),
            })
        })
    }

    pub fn values(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "🧮️evaluation", "cases")?, |row| {
            let env: BTreeMap<String, Value> = members(row, "env")?.iter().map(|(name, entry)| value_of(entry).map(|value| (name.clone(), value))).collect::<Result<_, _>>()?;
            Ok(match evaluate(&parsed(text(row, "source")?)?, &env) {
                Ok(value) => value_json(&value),
                Err(error) => failure(&error),
            })
        })
    }

    pub fn parameters(ctx: &Context<'_>) -> Result<Outcome, String> {
        keyed(&rows(ctx, "🕸️parameters", "cases")?, |row| {
            let resolved = evaluate_all_declared(&formulas(row, "params")?, &formulas(row, "overrides")?, &kind_table(row, "declared")?);
            Ok(object(vec![
                ("order", Json::Array(resolved.order.iter().map(|name| word(name)).collect())),
                ("values", Json::Object(resolved.values.iter().map(|(name, value)| (name.clone(), value_json(value))).collect())),
                ("errors", Json::Object(resolved.errors.iter().map(|(name, error)| (name.clone(), error_json(error))).collect())),
            ]))
        })
    }
}

/// 🧪️ Subject role only — the oracle is Python's `ast`, `networkx` and `jsonschema` in `🐍️.py`.
pub fn adapter() -> Adapter {
    let built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    let built = built
        .subject("syntax-trees", subject::syntax_trees)
        .subject("canonical-text", subject::canonical_text)
        .subject("syntax-errors", subject::syntax_errors)
        .subject("kinds", subject::kinds)
        .subject("values", subject::values)
        .subject("parameters", subject::parameters);
    built
}
