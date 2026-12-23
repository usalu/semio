//! 🌀️ Scalar functions and constants, shared by the function operators and the formula evaluator.

use super::declaration::{number, channel, Declaration, NUMBER};
use flow_extension_sdk::authoring::{number as output, outputs, read_integer, read_number};
use flow_extension_sdk::immediate_operator;
use neural_engine::{ChannelSpec, EvalError, Registry};

/// 🚫️ Refusal of an argument outside the domain of a function.
pub(super) type Refusal = &'static str;

const EXACT: u64 = 1 << 53;

/// 📐️ Arc sine of a value in [-1, 1].
pub(super) fn arc_sine(x: f64) -> Result<f64, Refusal> {
    if x.abs() <= 1.0 { Ok(x.asin()) } else { Err("arc sine needs a value between -1 and 1") }
}

/// 📐️ Arc cosine of a value in [-1, 1].
pub(super) fn arc_cosine(x: f64) -> Result<f64, Refusal> {
    if x.abs() <= 1.0 { Ok(x.acos()) } else { Err("arc cosine needs a value between -1 and 1") }
}

/// 🪵️ Natural logarithm of a positive number.
pub(super) fn natural_logarithm(x: f64) -> Result<f64, Refusal> {
    if x > 0.0 { Ok(x.ln()) } else { Err("a logarithm needs a number above zero") }
}

/// 🪵️ Logarithm to a base.
pub(super) fn logarithm(x: f64, base: f64) -> Result<f64, Refusal> {
    if x <= 0.0 {
        Err("a logarithm needs a number above zero")
    } else if base <= 0.0 || base == 1.0 {
        Err("a logarithm needs a base above zero other than 1")
    } else if base == 10.0 {
        Ok(x.log10())
    } else if base == 2.0 {
        Ok(x.log2())
    } else {
        Ok(x.ln() / base.ln())
    }
}

/// ⚡️ a raised to the power of b, where the result is a real number.
pub(super) fn power(base: f64, exponent: f64) -> Result<f64, Refusal> {
    if base == 0.0 && exponent < 0.0 {
        Err("zero cannot be raised to a negative power")
    } else if base < 0.0 && exponent.fract() != 0.0 {
        Err("a negative number has no real power with a fractional exponent")
    } else {
        Ok(base.powf(exponent))
    }
}

/// 🧲️ The multiple of a step nearest to a number, halves away from zero.
pub(super) fn snap(value: f64, step: f64) -> Result<f64, Refusal> {
    if step <= 0.0 {
        return Err("a step needs to be above zero");
    }
    let steps = value / step;
    if !(steps.abs() < EXACT as f64) {
        return Ok(value);
    }
    let per_unit = step.recip().round();
    Ok(if per_unit >= 1.0 && step == per_unit.recip() { (value * per_unit).round() / per_unit } else { steps.round() * step })
}

/// 📍️ Where a value lies on the way from one number to another, also when their difference overflows.
pub(super) fn fraction_between(value: f64, from: f64, to: f64) -> f64 {
    let (part, span) = (value - from, to - from);
    if part.is_finite() && span.is_finite() { part / span } else { (value / 2.0 - from / 2.0) / (to / 2.0 - from / 2.0) }
}

/// 🌱️ Real root of a degree; negative numbers have one only for odd whole degrees.
pub(super) fn root(x: f64, degree: f64) -> Result<f64, Refusal> {
    if degree == 0.0 {
        return Err("a root needs a degree other than zero");
    }
    if x < 0.0 && !(degree.fract() == 0.0 && (degree % 2.0).abs() == 1.0) {
        return Err("a negative number only has roots of odd degree");
    }
    let magnitude = if degree == 2.0 { x.abs().sqrt() } else if degree == 3.0 { x.abs().cbrt() } else { x.abs().powf(degree.recip()) };
    Ok(if x < 0.0 { -magnitude } else { magnitude })
}

/// ➕️ -1, 0 or 1 after the sign of a number.
pub(super) fn sign(x: f64) -> f64 {
    if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { 0.0 }
}

/// 🗜️ A value limited to a range.
pub(super) fn clamp(value: f64, low: f64, high: f64) -> Result<f64, Refusal> {
    if low <= high { Ok(value.clamp(low, high)) } else { Err("low is greater than high") }
}

/// 📏️ The point at fraction `t` from one number to another.
pub(super) fn lerp(from: f64, to: f64, t: f64) -> f64 {
    from * (1.0 - t) + to * t
}

/// 🛝️ Smooth Hermite step from 0 at the low edge to 1 at the high edge.
pub(super) fn smooth_step(value: f64, low: f64, high: f64) -> Result<f64, Refusal> {
    if low == high {
        return Err("the two edges are equal");
    }
    let t = fraction_between(value, low, high).clamp(0.0, 1.0);
    Ok(t * t * (3.0 - 2.0 * t))
}

/// ❗️ Factorial of a whole number from 0 to 170.
pub(super) fn factorial(n: f64) -> Result<f64, Refusal> {
    if n.fract() != 0.0 || !(0.0..=170.0).contains(&n) {
        return Err("a factorial needs a whole number from 0 to 170");
    }
    Ok((2..=n as u32).fold(1.0, |product, factor| product * f64::from(factor)))
}

fn euclid(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn whole(a: i64, b: i64) -> Result<(u64, u64), Refusal> {
    let (a, b) = (a.unsigned_abs(), b.unsigned_abs());
    if a <= EXACT && b <= EXACT { Ok((a, b)) } else { Err("the whole number is too large") }
}

/// 🤝️ Greatest common divisor of two whole numbers.
pub(super) fn greatest_common_divisor(a: i64, b: i64) -> Result<f64, Refusal> {
    let (a, b) = whole(a, b)?;
    Ok(euclid(a, b) as f64)
}

/// 🔗️ Least common multiple of two whole numbers.
pub(super) fn least_common_multiple(a: i64, b: i64) -> Result<f64, Refusal> {
    let (a, b) = whole(a, b)?;
    if a == 0 || b == 0 {
        return Ok(0.0);
    }
    (a / euclid(a, b)).checked_mul(b).filter(|multiple| *multiple <= EXACT).map(|multiple| multiple as f64).ok_or("the result is too large to be exact")
}

/// 🚫️ The evaluation error of a refusal.
pub(super) fn refused(refusal: Refusal) -> EvalError {
    EvalError::InvalidInput(refusal.into())
}

macro_rules! unary {
    ($($(#[$meta:meta])* $name:ident => $output:literal, $body:expr;)*) => {
        $(immediate_operator!($(#[$meta])* $name, |input| {
            let operation: fn(f64) -> Result<f64, Refusal> = $body;
            let value = operation(read_number(input, "number")?).map_err(refused)?;
            Ok(outputs([($output, output(value)?)]))
        });)*
    };
}

unary! {
    /// 📐️ Angle of a sine.
    ArcSine => "angle", arc_sine;
    /// 📐️ Angle of a cosine.
    ArcCosine => "angle", arc_cosine;
    /// 📐️ Angle of a tangent.
    ArcTangent => "angle", |x| Ok(x.atan());
    /// 〰️ Hyperbolic sine.
    HyperbolicSine => "sine", |x| Ok(x.sinh());
    /// 🌉️ Hyperbolic cosine.
    HyperbolicCosine => "cosine", |x| Ok(x.cosh());
    /// 🪢️ Hyperbolic tangent.
    HyperbolicTangent => "tangent", |x| Ok(x.tanh());
    /// 🧭️ Radians as degrees.
    Degrees => "degrees", |x| Ok(x.to_degrees());
    /// 🎡️ Degrees as radians.
    Radians => "radians", |x| Ok(x.to_radians());
    /// 📈️ e raised to a number.
    Exponential => "exponential", |x| Ok(x.exp());
    /// 🪵️ Natural logarithm.
    NaturalLogarithm => "logarithm", natural_logarithm;
    /// ➕️ Sign of a number.
    Sign => "sign", |x| Ok(sign(x));
    /// ✂️ Number without its decimals.
    Truncate => "truncated", |x| Ok(x.trunc());
    /// 🍰️ Decimals of a number, with its sign.
    Fraction => "fraction", |x| Ok(x.fract());
    /// ❗️ Product of all whole numbers up to n.
    Factorial => "factorial", factorial;
}

immediate_operator!(
    /// 🧭️ Angle of the direction (x, y).
    ArcTangent2, |input| {
        let (y, x) = (read_number(input, "y")?, read_number(input, "x")?);
        Ok(outputs([("angle", output(y.atan2(x))?)]))
    }
);
immediate_operator!(
    /// 🪵️ Logarithm of a number to a base.
    Logarithm, |input| {
        let value = logarithm(read_number(input, "number")?, read_number(input, "base")?).map_err(refused)?;
        Ok(outputs([("logarithm", output(value)?)]))
    }
);
immediate_operator!(
    /// 🌱️ Root of a degree.
    Root, |input| {
        let value = root(read_number(input, "number")?, read_number(input, "degree")?).map_err(refused)?;
        Ok(outputs([("root", output(value)?)]))
    }
);
immediate_operator!(
    /// 🧲️ Rounds a number to the nearest multiple of a step.
    Snap, |input| {
        let value = snap(read_number(input, "number")?, read_number(input, "step")?).map_err(refused)?;
        Ok(outputs([("snapped", output(value)?)]))
    }
);
immediate_operator!(
    /// 🗜️ Limits a number to a range.
    Clamp, |input| {
        let value = clamp(read_number(input, "value")?, read_number(input, "low")?, read_number(input, "high")?).map_err(refused)?;
        Ok(outputs([("clamped", output(value)?)]))
    }
);
immediate_operator!(
    /// 📏️ Blends two numbers.
    Lerp, |input| {
        let value = lerp(read_number(input, "from")?, read_number(input, "to")?, read_number(input, "t")?);
        Ok(outputs([("interpolated", output(value)?)]))
    }
);
immediate_operator!(
    /// 🛝️ Eases a number between two edges.
    SmoothStep, |input| {
        let value = smooth_step(read_number(input, "value")?, read_number(input, "low")?, read_number(input, "high")?).map_err(refused)?;
        Ok(outputs([("smoothed", output(value)?)]))
    }
);
immediate_operator!(
    /// 🤝️ Greatest common divisor.
    GreatestCommonDivisor, |input| {
        let value = greatest_common_divisor(read_integer(input, "a")?, read_integer(input, "b")?).map_err(refused)?;
        Ok(outputs([("divisor", output(value)?)]))
    }
);
immediate_operator!(
    /// 🔗️ Least common multiple.
    LeastCommonMultiple, |input| {
        let value = least_common_multiple(read_integer(input, "a")?, read_integer(input, "b")?).map_err(refused)?;
        Ok(outputs([("multiple", output(value)?)]))
    }
);
immediate_operator!(
    /// 🥧️ Ratio of a circle's circumference to its diameter.
    Pi, |_input| Ok(outputs([("pi", output(std::f64::consts::PI)?)]))
);
immediate_operator!(
    /// 🔄️ Full turn in radians.
    Tau, |_input| Ok(outputs([("tau", output(std::f64::consts::TAU)?)]))
);
immediate_operator!(
    /// 📈️ Base of the natural logarithm.
    Euler, |_input| Ok(outputs([("e", output(std::f64::consts::E)?)]))
);

fn value_in(default: f64) -> ChannelSpec {
    number("N", "Num", "number", "Number", default)
}

fn result(code: &str, abbreviation: &str, name: &str, full_name: &str) -> Vec<ChannelSpec> {
    vec![channel(code, abbreviation, name, full_name, NUMBER)]
}

const ONE: &[&[&str]] = &[&["number"]];
const TWO: &[&[&str]] = &[&["number", "number"]];
const THREE: &[&[&str]] = &[&["number", "number", "number"]];

/// 📦️ Registers the function and constant operators.
pub(super) fn register(registry: &mut Registry) {
    macro_rules! one {
        ($id:literal, $name:literal, $abbreviation:literal, $icon:literal, $group:literal, $summary:literal, $default:expr, $result:expr, $operator:ident) => {
            Declaration { id: $id, name: $name, abbreviation: $abbreviation, icon: $icon, group: $group, summary: $summary }.register(registry, vec![value_in($default)], $result, ONE, NUMBER, || Box::new($operator))
        };
    }
    let angle = || result("A", "Ang", "angle", "Angle");
    one!("math.asin", "Arc Sine", "Asin", "🔙️", "Trigonometry", "Angle in radians whose sine is the number.", 0.0, angle(), ArcSine);
    one!("math.acos", "Arc Cosine", "Acos", "🐚️", "Trigonometry", "Angle in radians whose cosine is the number.", 1.0, angle(), ArcCosine);
    one!("math.atan", "Arc Tangent", "Atan", "🪝️", "Trigonometry", "Angle in radians whose tangent is the number.", 0.0, angle(), ArcTangent);
    one!("math.sinh", "Hyperbolic Sine", "Sinh", "🪁️", "Trigonometry", "Hyperbolic sine of a number.", 0.0, result("S", "Sinh", "sine", "Sine"), HyperbolicSine);
    one!("math.cosh", "Hyperbolic Cosine", "Cosh", "🌉️", "Trigonometry", "Hyperbolic cosine of a number.", 0.0, result("C", "Cosh", "cosine", "Cosine"), HyperbolicCosine);
    one!("math.tanh", "Hyperbolic Tangent", "Tanh", "🐍️", "Trigonometry", "Hyperbolic tangent of a number.", 0.0, result("T", "Tanh", "tangent", "Tangent"), HyperbolicTangent);
    one!("math.degrees", "Degrees", "Deg", "🎓️", "Trigonometry", "Converts an angle from radians to degrees.", 0.0, result("D", "Deg", "degrees", "Degrees"), Degrees);
    one!("math.radians", "Radians", "Rad", "🎡️", "Trigonometry", "Converts an angle from degrees to radians.", 0.0, result("R", "Rad", "radians", "Radians"), Radians);
    one!("math.exp", "Exponential", "Exp", "🚀️", "Functions", "Raises e to the number.", 0.0, result("E", "Exp", "exponential", "Exponential"), Exponential);
    one!("math.ln", "Natural Log", "Ln", "🪵️", "Functions", "Natural logarithm of a number above zero.", 1.0, result("L", "Ln", "logarithm", "Logarithm"), NaturalLogarithm);
    one!("math.sign", "Sign", "Sgn", "🚦️", "Functions", "Gives -1, 0 or 1 after the sign of the number.", 0.0, result("S", "Sign", "sign", "Sign"), Sign);
    one!("math.truncate", "Truncate", "Trnc", "✂️", "Rounding", "Drops the decimals of a number.", 0.0, result("T", "Trnc", "truncated", "Truncated"), Truncate);
    one!("math.fraction", "Fraction", "Frac", "🍰️", "Rounding", "Keeps only the decimals of a number.", 0.0, result("F", "Frac", "fraction", "Fraction"), Fraction);
    one!("math.factorial", "Factorial", "Fact", "❗️", "Functions", "Product of the whole numbers from 1 to the number.", 0.0, result("F", "Fact", "factorial", "Factorial"), Factorial);

    Declaration { id: "math.atan2", name: "Arc Tangent 2", abbreviation: "At2", icon: "🧭️", group: "Trigonometry", summary: "Angle in radians of the direction given by x and y." }
        .register(registry, vec![number("Y", "Y", "y", "Y", 0.0), number("X", "X", "x", "X", 1.0)], angle(), TWO, NUMBER, || Box::new(ArcTangent2));
    Declaration { id: "math.log", name: "Logarithm", abbreviation: "Log", icon: "🌲️", group: "Functions", summary: "Logarithm of a number to a base." }
        .register(registry, vec![value_in(1.0), number("B", "Base", "base", "Base", 10.0)], result("L", "Log", "logarithm", "Logarithm"), TWO, NUMBER, || Box::new(Logarithm));
    Declaration { id: "math.root", name: "Root", abbreviation: "Root", icon: "🥕️", group: "Functions", summary: "Root of a number for a degree, the square root by default." }
        .register(registry, vec![value_in(0.0), number("D", "Deg", "degree", "Degree", 2.0)], result("R", "Root", "root", "Root"), TWO, NUMBER, || Box::new(Root));
    Declaration { id: "math.snap", name: "Snap to Step", abbreviation: "Snap", icon: "🧲️", group: "Rounding", summary: "Rounds a number to the nearest multiple of a step." }
        .register(registry, vec![value_in(0.0), number("St", "Step", "step", "Step", 1.0)], result("Sn", "Snpd", "snapped", "Snapped"), TWO, NUMBER, || Box::new(Snap));
    Declaration { id: "math.clamp", name: "Clamp", abbreviation: "Clmp", icon: "🤏️", group: "Functions", summary: "Limits a number to a range." }.register(
        registry,
        vec![number("V", "Val", "value", "Value", 0.0), number("L", "Low", "low", "Low", 0.0), number("H", "High", "high", "High", 1.0)],
        result("C", "Clmp", "clamped", "Clamped"),
        THREE,
        NUMBER,
        || Box::new(Clamp),
    );
    Declaration { id: "math.lerp", name: "Lerp", abbreviation: "Lerp", icon: "🎚️", group: "Functions", summary: "Blends from one number to another by a fraction." }.register(
        registry,
        vec![number("F", "From", "from", "From", 0.0), number("T", "To", "to", "To", 1.0), number("P", "At", "t", "Fraction", 0.5)],
        result("I", "Lerp", "interpolated", "Interpolated"),
        THREE,
        NUMBER,
        || Box::new(Lerp),
    );
    Declaration { id: "math.smoothStep", name: "Smooth Step", abbreviation: "Smth", icon: "🛝️", group: "Functions", summary: "Eases from 0 to 1 while the value passes from low to high." }.register(
        registry,
        vec![number("V", "Val", "value", "Value", 0.5), number("L", "Low", "low", "Low Edge", 0.0), number("H", "High", "high", "High Edge", 1.0)],
        result("S", "Smth", "smoothed", "Smoothed"),
        THREE,
        NUMBER,
        || Box::new(SmoothStep),
    );
    Declaration { id: "math.greatestCommonDivisor", name: "Greatest Common Divisor", abbreviation: "GCD", icon: "🤝️", group: "Functions", summary: "Largest whole number that divides both numbers." }
        .register(registry, vec![number("A", "A", "a", "First", 0.0), number("B", "B", "b", "Second", 0.0)], result("D", "GCD", "divisor", "Divisor"), TWO, NUMBER, || Box::new(GreatestCommonDivisor));
    Declaration { id: "math.leastCommonMultiple", name: "Least Common Multiple", abbreviation: "LCM", icon: "🔗️", group: "Functions", summary: "Smallest whole number that both numbers divide." }
        .register(registry, vec![number("A", "A", "a", "First", 1.0), number("B", "B", "b", "Second", 1.0)], result("M", "LCM", "multiple", "Multiple"), TWO, NUMBER, || Box::new(LeastCommonMultiple));
    Declaration { id: "math.pi", name: "Pi", abbreviation: "π", icon: "🥧️", group: "Constants", summary: "The constant pi." }.register(registry, vec![], result("P", "Pi", "pi", "Pi"), &[], NUMBER, || Box::new(Pi));
    Declaration { id: "math.tau", name: "Tau", abbreviation: "τ", icon: "🎂️", group: "Constants", summary: "The constant tau, a full turn in radians." }.register(registry, vec![], result("T", "Tau", "tau", "Tau"), &[], NUMBER, || Box::new(Tau));
    Declaration { id: "math.e", name: "Euler's Number", abbreviation: "e", icon: "🌀️", group: "Constants", summary: "The constant e, the base of the natural logarithm." }.register(registry, vec![], result("E", "e", "e", "Euler"), &[], NUMBER, || Box::new(Euler));
}
