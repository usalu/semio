//! ➕️ Arithmetic, comparison, rounding and trigonometry on numbers, points and vectors, with their ordered folds.

use super::declaration::{channel, coordinates, list, number, register_signatures, Declaration, ADDABLE, NUMBER};
use super::functions::{fraction_between, lerp, power, refused};
use super::output;
use super::retained::{retained_operator, Kernel};
use super::statistics::Compensated;
use super::vector::{add, subtract};
use flow_extension_sdk::authoring::read_number;
use neural_engine::{ChannelSpec, Dictionary, EvalError, Registry, Value, VariadicSpec};
use semio_framework_value::DslValue;

#[derive(Clone, Copy)]
enum Action {
    Add,
    Subtract,
    Move,
    Multiply,
    Divide,
    Power,
    Modulo,
    Negate,
    Abs,
    Sqrt,
    Min,
    Max,
    Floor,
    Ceil,
    Round,
    Sin,
    Cos,
    Tan,
    Remap,
    Random,
    PassThrough,
    Sum,
}

macro_rules! arithmetic {
    ($($(#[$meta:meta])* $name:ident;)*) => {
        $(retained_operator!($(#[$meta])* $name, Arithmetic::new(Action::$name));)*
    };
}

arithmetic! {
    /// ➕️ Adds numbers, points, or vectors.
    Add;
    /// ➖️ Subtracts numbers, points, or vectors.
    Subtract;
    /// 🚚️ Moves a point or vector by a vector.
    Move;
    /// ✖️ Multiplies two numbers.
    Multiply;
    /// ➗️ Divides a by b.
    Divide;
    /// ⚡️ Raises a to the power of b.
    Power;
    /// 🪙️ Remainder of a divided by b, with the sign of a.
    Modulo;
    /// ➖️ Negates a number.
    Negate;
    /// 📏️ Absolute value.
    Abs;
    /// 🌱️ Square root.
    Sqrt;
    /// ⬇️ Smaller of two numbers.
    Min;
    /// ⬆️ Larger of two numbers.
    Max;
    /// 🔽️ Rounds down.
    Floor;
    /// 🔼️ Rounds up.
    Ceil;
    /// ⭕️ Rounds halves away from zero.
    Round;
    /// 〰️ Sine of radians.
    Sin;
    /// 🌊️ Cosine of radians.
    Cos;
    /// 📐️ Tangent of radians.
    Tan;
    /// 🗺️ Remaps a value from one range to another.
    Remap;
    /// 🎲️ Seeded random number between two bounds.
    Random;
    /// ➡️ Forwards the number unchanged.
    PassThrough;
    /// 🧮️ Sums all numbers of a list.
    Sum;
}

fn compute(action: Action, input: &Dictionary) -> Result<DslValue, EvalError> {
    let one = |channel: &str, value: f64| -> Result<DslValue, EvalError> { Ok(output::channels([(channel, output::number(value)?)])) };
    let unary = |channel: &str, operation: fn(f64) -> f64| -> Result<DslValue, EvalError> { one(channel, operation(read_number(input, "number")?)) };
    let binary = |channel: &str, operation: fn(f64, f64) -> f64| -> Result<DslValue, EvalError> { one(channel, operation(read_number(input, "a")?, read_number(input, "b")?)) };
    match action {
        Action::Add => pair(input, "sum", |a, b| a + b, add),
        Action::Subtract => pair(input, "difference", |a, b| a - b, subtract),
        Action::Move => {
            let (schema, subject) = output::read_coordinates(input, "subject")?;
            let (_, offset) = output::read_coordinates(input, "offset")?;
            let moved = output::coordinates(schema, add(subject, offset))?;
            let (channel, empty) = if schema == "point" { ("point", "vector") } else { ("vector", "point") };
            Ok(output::channels([(channel, moved), (empty, DslValue::Null)]))
        }
        Action::Multiply => binary("product", |a, b| a * b),
        Action::Divide => {
            if read_number(input, "b")? == 0.0 {
                return Err(EvalError::InvalidInput("divide by zero".into()));
            }
            binary("quotient", |a, b| a / b)
        }
        Action::Power => one("power", power(read_number(input, "a")?, read_number(input, "b")?).map_err(refused)?),
        Action::Modulo => {
            if read_number(input, "b")? == 0.0 {
                return Err(EvalError::InvalidInput("modulo by zero".into()));
            }
            binary("modulo", |a, b| a % b)
        }
        Action::Negate => unary("negated", |number| -number),
        Action::Abs => unary("absolute", f64::abs),
        Action::Sqrt => {
            if read_number(input, "number")? < 0.0 {
                return Err(EvalError::InvalidInput("square root of a negative number".into()));
            }
            unary("root", f64::sqrt)
        }
        Action::Min => binary("minimum", f64::min),
        Action::Max => binary("maximum", f64::max),
        Action::Floor => unary("floor", f64::floor),
        Action::Ceil => unary("ceiling", f64::ceil),
        Action::Round => unary("rounded", f64::round),
        Action::Sin => unary("sine", f64::sin),
        Action::Cos => unary("cosine", f64::cos),
        Action::Tan => unary("tangent", f64::tan),
        Action::Remap => {
            let value = read_number(input, "value")?;
            let (from_min, from_max) = (read_number(input, "fromMin")?, read_number(input, "fromMax")?);
            let (to_min, to_max) = (read_number(input, "toMin")?, read_number(input, "toMax")?);
            if from_max == from_min {
                return Err(EvalError::InvalidInput("remap span is zero".into()));
            }
            one("remapped", lerp(to_min, to_max, fraction_between(value, from_min, from_max)))
        }
        Action::Random => {
            let (min, max) = (read_number(input, "min")?, read_number(input, "max")?);
            let unit = super::random::seeded_unit(read_number(input, "seed")?);
            one("random", min + (max - min) * unit)
        }
        Action::PassThrough => unary("numberOut", |number| number),
        Action::Sum => Err(EvalError::InvalidInput("sum expects a list".into())),
    }
}

fn pair(input: &Dictionary, channel: &str, numbers: fn(f64, f64) -> f64, vectors: fn([f64; 3], [f64; 3]) -> [f64; 3]) -> Result<DslValue, EvalError> {
    let structured = input.get("a").and_then(Value::as_dictionary).and_then(Dictionary::schema).filter(|schema| *schema == "point" || *schema == "vector");
    let value = match structured {
        Some(_) => {
            let (schema, a) = output::read_coordinates(input, "a")?;
            let (_, b) = output::read_coordinates(input, "b")?;
            output::coordinates(schema, vectors(a, b))?
        }
        None => output::number(numbers(read_number(input, "a")?, read_number(input, "b")?))?,
    };
    Ok(output::channels([(channel, value)]))
}

const INDEX_DIGITS: usize = usize::MAX.ilog10() as usize + 1;

#[derive(Default)]
enum Order {
    #[default]
    Classify,
    Digits(usize),
    Aliases {
        previous: Option<(usize, usize)>,
        next: Option<(usize, usize)>,
    },
}

#[derive(Clone, Copy)]
enum Total {
    Number(Compensated),
    Coordinates(&'static str, [f64; 3]),
}

#[derive(Default)]
struct ListFold {
    order: Order,
    rank: usize,
    max_digits: usize,
    total: Option<Total>,
}

fn index_text(mut index: usize, buffer: &mut [u8; INDEX_DIGITS]) -> &str {
    let mut at = buffer.len();
    loop {
        at -= 1;
        buffer[at] = b'0' + (index % 10) as u8;
        index /= 10;
        if index == 0 {
            return std::str::from_utf8(&buffer[at..]).expect("index consists of ASCII digits");
        }
    }
}

impl ListFold {
    fn step(&mut self, list: &Dictionary, structured: bool) -> Result<Option<DslValue>, EvalError> {
        let entry = list.entry_at_rank(self.rank);
        let mut index = None;
        match &mut self.order {
            Order::Classify => {
                if let Some((key, _)) = entry {
                    if let Ok(key_index) = key.parse::<usize>() {
                        if key == index_text(key_index, &mut [0; INDEX_DIGITS]) {
                            self.max_digits = self.max_digits.max(key.len());
                        } else {
                            self.order = Order::Aliases { previous: None, next: None };
                            self.rank = 0;
                            return Ok(None);
                        }
                    }
                } else {
                    self.order = Order::Digits(1);
                    self.rank = 0;
                    return Ok(None);
                }
            }
            Order::Digits(digits) => {
                if *digits > self.max_digits {
                    return self.finish(structured).map(Some);
                }
                if let Some((key, _)) = entry {
                    if key.len() == *digits {
                        index = key.parse::<usize>().ok();
                    }
                } else {
                    *digits += 1;
                    self.rank = 0;
                    return Ok(None);
                }
            }
            Order::Aliases { previous, next } => {
                if let Some((key, _)) = entry {
                    if let Ok(index) = key.parse::<usize>() {
                        let candidate = (index, self.rank);
                        if previous.is_none_or(|previous| candidate > previous) && next.is_none_or(|next| candidate < next) {
                            *next = Some(candidate);
                        }
                    }
                } else {
                    let Some(found) = next.take() else {
                        return self.finish(structured).map(Some);
                    };
                    *previous = Some(found);
                    self.rank = 0;
                    self.accumulate(list, found.0, structured)?;
                    return Ok(None);
                }
            }
        }
        self.rank += 1;
        if let Some(index) = index {
            self.accumulate(list, index, structured)?;
        }
        Ok(None)
    }

    fn accumulate(&mut self, list: &Dictionary, index: usize, structured: bool) -> Result<(), EvalError> {
        let mut buffer = [0; INDEX_DIGITS];
        let key = index_text(index, &mut buffer);
        let value = list.get(key).ok_or_else(|| EvalError::MissingInput(key.into()))?;
        let total = self.total.unwrap_or_else(|| match value.as_dictionary().and_then(Dictionary::schema).filter(|_| structured) {
            Some("point") => Total::Coordinates("point", [0.0; 3]),
            Some("vector") => Total::Coordinates("vector", [0.0; 3]),
            _ => Total::Number(Compensated::default()),
        });
        self.total = Some(match total {
            Total::Number(mut total) => {
                total.add(output::item_number(value, key)?);
                Total::Number(total)
            }
            Total::Coordinates(schema, total) => {
                let (_, value) = output::read_coordinates(list, key)?;
                Total::Coordinates(schema, add(total, value))
            }
        });
        Ok(())
    }

    fn finish(&self, structured: bool) -> Result<DslValue, EvalError> {
        let value = match self.total {
            Some(Total::Number(total)) => output::number(total.value())?,
            Some(Total::Coordinates(schema, total)) => output::coordinates(schema, total)?,
            None if structured => return Err(EvalError::MissingInput("items".into())),
            None => output::number(0.0)?,
        };
        Ok(output::channels([("sum", value)]))
    }
}

struct Arithmetic {
    action: Action,
    fold: ListFold,
}

impl Arithmetic {
    fn new(action: Action) -> Self {
        Self { action, fold: ListFold::default() }
    }
}

impl Kernel for Arithmetic {
    fn step(&mut self, input: &Dictionary) -> Result<Option<DslValue>, EvalError> {
        match self.action {
            Action::Sum => self.fold.step(output::read_list(input, "list")?, false),
            Action::Add => match input.get("items").and_then(Value::as_dictionary) {
                Some(items) => self.fold.step(items, true),
                None => compute(self.action, input).map(Some),
            },
            _ => compute(self.action, input).map(Some),
        }
    }
}

const NUMBERS: &[&[&str]] = &[&["number"]];
const PAIRS: &[&[&str]] = &[&["number", "number"]];
const ADDABLE_PAIRS: &[&[&str]] = &[&["number", "number"], &["point", "point"], &["vector", "vector"]];

fn a(default: f64) -> ChannelSpec {
    number("A", "A", "a", "First", default)
}

fn b(default: f64) -> ChannelSpec {
    number("B", "B", "b", "Second", default)
}

fn value_in() -> ChannelSpec {
    number("N", "Num", "number", "Number", 0.0)
}

fn result(code: &str, abbreviation: &str, name: &str, full_name: &str) -> Vec<ChannelSpec> {
    vec![channel(code, abbreviation, name, full_name, NUMBER)]
}

/// 📦️ Registers the arithmetic operators.
pub(super) fn register(registry: &mut Registry) {
    let addable = |spec: ChannelSpec| spec.with_value_types(ADDABLE);
    let sum = || vec![channel("S", "Sum", "sum", "Sum", ADDABLE)];
    Declaration { id: "math.add", name: "Add", abbreviation: "Add", icon: "➕️", group: "Arithmetic", summary: "Adds numbers, points or vectors." }
        .register(registry, vec![addable(a(0.0)), addable(b(0.0))], sum(), ADDABLE_PAIRS, ADDABLE, || Box::new(Add));
    let mut variadic = Declaration { id: "math.addVariadic", name: "Add Many", abbreviation: "Add+", icon: "🧺️", group: "Arithmetic", summary: "Adds any number of numbers, points or vectors." }.info(vec![], sum());
    variadic.variadic_input = Some(VariadicSpec { slot_key: "items".into(), min: 2, max: None });
    register_signatures(registry, variadic, &[&["number"], &["point"], &["vector"]], ADDABLE, || Box::new(Add));
    Declaration { id: "math.subtract", name: "Subtract", abbreviation: "Sub", icon: "➖️", group: "Arithmetic", summary: "Subtracts b from a for numbers, points or vectors." }
        .register(registry, vec![addable(a(0.0)), addable(b(0.0))], vec![channel("D", "Dif", "difference", "Difference", ADDABLE)], ADDABLE_PAIRS, ADDABLE, || Box::new(Subtract));
    Declaration { id: "math.multiply", name: "Multiply", abbreviation: "Mul", icon: "✖️", group: "Arithmetic", summary: "Multiplies two numbers." }
        .register(registry, vec![a(1.0), b(1.0)], result("P", "Prd", "product", "Product"), PAIRS, NUMBER, || Box::new(Multiply));
    Declaration { id: "math.divide", name: "Divide", abbreviation: "Div", icon: "➗️", group: "Arithmetic", summary: "Divides a by b." }
        .register(registry, vec![a(1.0), b(1.0)], result("Q", "Quo", "quotient", "Quotient"), PAIRS, NUMBER, || Box::new(Divide));
    Declaration { id: "math.power", name: "Power", abbreviation: "Pow", icon: "⚡️", group: "Arithmetic", summary: "Raises a to the power of b." }
        .register(registry, vec![a(1.0), b(1.0)], result("P", "Pow", "power", "Power"), PAIRS, NUMBER, || Box::new(Power));
    Declaration { id: "math.modulo", name: "Modulo", abbreviation: "Mod", icon: "🪙️", group: "Arithmetic", summary: "Remainder of a divided by b, with the sign of a." }
        .register(registry, vec![a(0.0), b(1.0)], result("M", "Mod", "modulo", "Remainder"), PAIRS, NUMBER, || Box::new(Modulo));
    Declaration { id: "math.negate", name: "Negate", abbreviation: "Neg", icon: "🙃️", group: "Arithmetic", summary: "Flips the sign of a number." }
        .register(registry, vec![value_in()], result("N", "Neg", "negated", "Negated"), NUMBERS, NUMBER, || Box::new(Negate));
    Declaration { id: "math.abs", name: "Absolute", abbreviation: "Abs", icon: "📏️", group: "Arithmetic", summary: "Distance of a number from zero." }
        .register(registry, vec![value_in()], result("A", "Abs", "absolute", "Absolute"), NUMBERS, NUMBER, || Box::new(Abs));
    Declaration { id: "math.sqrt", name: "Square Root", abbreviation: "Sqrt", icon: "🌱️", group: "Functions", summary: "Square root of a number of zero or more." }
        .register(registry, vec![value_in()], result("R", "Root", "root", "Root"), NUMBERS, NUMBER, || Box::new(Sqrt));
    Declaration { id: "math.min", name: "Minimum", abbreviation: "Min", icon: "🕳️", group: "Arithmetic", summary: "Smaller of two numbers." }
        .register(registry, vec![a(0.0), b(0.0)], result("Mi", "Min", "minimum", "Minimum"), PAIRS, NUMBER, || Box::new(Min));
    Declaration { id: "math.max", name: "Maximum", abbreviation: "Max", icon: "🏔️", group: "Arithmetic", summary: "Larger of two numbers." }
        .register(registry, vec![a(0.0), b(0.0)], result("Ma", "Max", "maximum", "Maximum"), PAIRS, NUMBER, || Box::new(Max));
    Declaration { id: "math.floor", name: "Floor", abbreviation: "Flr", icon: "⚓️", group: "Rounding", summary: "Rounds down to a whole number." }
        .register(registry, vec![value_in()], result("F", "Flr", "floor", "Floor"), NUMBERS, NUMBER, || Box::new(Floor));
    Declaration { id: "math.ceil", name: "Ceiling", abbreviation: "Ceil", icon: "🎈️", group: "Rounding", summary: "Rounds up to a whole number." }
        .register(registry, vec![value_in()], result("C", "Ceil", "ceiling", "Ceiling"), NUMBERS, NUMBER, || Box::new(Ceil));
    Declaration { id: "math.round", name: "Round", abbreviation: "Rnd", icon: "⭕️", group: "Rounding", summary: "Rounds to the nearest whole number, halves away from zero." }
        .register(registry, vec![value_in()], result("R", "Rnd", "rounded", "Rounded"), NUMBERS, NUMBER, || Box::new(Round));
    Declaration { id: "math.sin", name: "Sine", abbreviation: "Sin", icon: "〰️", group: "Trigonometry", summary: "Sine of an angle in radians." }
        .register(registry, vec![value_in()], result("S", "Sin", "sine", "Sine"), NUMBERS, NUMBER, || Box::new(Sin));
    Declaration { id: "math.cos", name: "Cosine", abbreviation: "Cos", icon: "🌊️", group: "Trigonometry", summary: "Cosine of an angle in radians." }
        .register(registry, vec![value_in()], result("C", "Cos", "cosine", "Cosine"), NUMBERS, NUMBER, || Box::new(Cos));
    Declaration { id: "math.tan", name: "Tangent", abbreviation: "Tan", icon: "📐️", group: "Trigonometry", summary: "Tangent of an angle in radians." }
        .register(registry, vec![value_in()], result("T", "Tan", "tangent", "Tangent"), NUMBERS, NUMBER, || Box::new(Tan));
    Declaration { id: "math.passThrough", name: "Number", abbreviation: "Num", icon: "➡️", group: "Arithmetic", summary: "Forwards a number unchanged." }
        .register(registry, vec![value_in()], result("N", "Num", "numberOut", "Number"), NUMBERS, NUMBER, || Box::new(PassThrough));
    Declaration { id: "math.remap", name: "Remap", abbreviation: "Map", icon: "🗺️", group: "Functions", summary: "Maps a value from one range to another." }.register(
        registry,
        vec![number("V", "Val", "value", "Value", 0.0), number("FL", "FrLo", "fromMin", "From Minimum", 0.0), number("FH", "FrHi", "fromMax", "From Maximum", 1.0), number("TL", "ToLo", "toMin", "To Minimum", 0.0), number("TH", "ToHi", "toMax", "To Maximum", 1.0)],
        result("R", "Rem", "remapped", "Remapped"),
        &[&["number", "number", "number", "number", "number"]],
        NUMBER,
        || Box::new(Remap),
    );
    Declaration { id: "math.random", name: "Random", abbreviation: "Rand", icon: "🎲️", group: "Random", summary: "Random number between two bounds for a seed." }.register(
        registry,
        vec![number("S", "Seed", "seed", "Seed", 0.0), number("L", "Min", "min", "Minimum", 0.0), number("H", "Max", "max", "Maximum", 1.0)],
        result("R", "Rnd", "random", "Random"),
        &[&["number", "number", "number"]],
        NUMBER,
        || Box::new(Random),
    );
    Declaration { id: "math.sum", name: "Sum", abbreviation: "Sum", icon: "🧮️", group: "Statistics", summary: "Sum of all numbers of a list." }
        .register(registry, vec![list("L", "List", "list", "List", NUMBER)], result("S", "Sum", "sum", "Sum"), &[&["list"]], NUMBER, || Box::new(Sum));
    Declaration { id: "math.move", name: "Move", abbreviation: "Move", icon: "🚚️", group: "Vector", summary: "Moves a point or vector by an offset." }.register(
        registry,
        vec![coordinates("Su", "Subj", "subject", "Subject", "point", [0.0; 3]), coordinates("O", "Off", "offset", "Offset", "vector", [0.0; 3])],
        vec![channel("P", "Pnt", "point", "Point", &["point"]), channel("V", "Vec", "vector", "Vector", &["vector"])],
        &[&["point", "vector"], &["vector", "vector"]],
        &["point", "vector"],
        || Box::new(Move),
    );
}
