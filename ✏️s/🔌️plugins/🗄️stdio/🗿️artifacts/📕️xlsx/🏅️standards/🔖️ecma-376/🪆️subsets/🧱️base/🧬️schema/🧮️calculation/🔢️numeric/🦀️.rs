//! 🔢️ Evaluates scalar worksheet numeric functions using the shared coercion and error model.

use super::{finite, Calc, Eval, Expr, Val, DIV0, NUM, VALUE};

mod series;

#[derive(Clone, Copy)]
pub(super) enum Rounding {
    Nearest,
    TowardZero,
    AwayFromZero,
}

impl Calc<'_> {
    pub(super) fn numeric_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let number = |position| self.argument(home, arguments, position).and_then(|value| value.number());
        match (name, arguments.len()) {
            ("PI", 0) => scalar_function(name, &[]),
            ("SIGN" | "INT" | "TRUNC" | "SQRT" | "EXP" | "LN" | "LOG10" | "LOG" | "SIN" | "COS" | "TAN" | "ACOS" | "ASIN" | "ATAN" | "ACOSH" | "ASINH" | "ATANH" | "COSH" | "SINH" | "TANH" | "DEGREES" | "RADIANS" | "SEC" | "CSC" | "COT" | "SECH" | "CSCH" | "COTH", 1) => scalar_function(name, &[number(0)?]),
            ("TRUNC" | "MOD" | "QUOTIENT" | "POWER" | "LOG" | "ATAN2", 2) => scalar_function(name, &[number(0)?, number(1)?]),
            ("ROUNDDOWN" | "ROUNDUP", 2) => {
                let mode = if name == "ROUNDUP" { Rounding::AwayFromZero } else { Rounding::TowardZero };
                finite(decimal_round(number(0)?, number(1)?, mode))
            }
            ("ACOT", 1) => finite(1.0_f64.atan2(number(0)?)),
            ("ACOTH", 1) => {
                let value = number(0)?;
                if value.abs() <= 1.0 { return Err(NUM); }
                finite(value.recip().atanh())
            }
            ("MROUND", 2) => {
                let (value, multiple) = (number(0)?, number(1)?);
                if value == 0.0 || multiple == 0.0 { return finite(0.0); }
                if value.is_sign_negative() != multiple.is_sign_negative() { return Err(NUM); }
                finite((value / multiple).round() * multiple)
            }
            ("MULTINOMIAL", 1..=255) => {
                let (answer, _) = self.fold_numbers(home, arguments, Ok((1.0, 0.0)), |result, value| {
                    let (answer, total) = result?;
                    if value < 0.0 { return Err(NUM); }
                    let value = value.trunc();
                    let next = total + value;
                    let coefficient = combinations(total, value)?.number()?;
                    Ok((answer * coefficient, next))
                })??;
                finite(answer)
            }
            ("SQRTPI", 1) => {
                let value = number(0)?;
                finite(value.sqrt() * std::f64::consts::PI.sqrt())
            }
            ("FACT" | "FACTDOUBLE", 1) => {
                let value = number(0)?;
                factorial(value, name == "FACTDOUBLE")
            }
            ("COMBIN" | "COMBINA" | "PERMUT" | "PERMUTATIONA", 2) => arrangements(name, number(0)?, number(1)?),
            ("EVEN" | "ODD", 1) => parity_round(number(0)?, name == "ODD"),
            ("CEILING" | "FLOOR", 2) => scalar_function(name, &[number(0)?, number(1)?]),
            ("CEILING.MATH" | "FLOOR.MATH", 1..=3) | ("CEILING.PRECISE" | "FLOOR.PRECISE" | "ISO.CEILING", 1..=2) => {
                let value = number(0)?;
                let significance = if arguments.get(1).is_some_and(Option::is_some) { number(1)?.abs() } else { 1.0 };
                let mode = if value < 0.0 && arguments.len() == 3 { number(2)? } else { 0.0 };
                scalar_function(name, &[value, significance, mode])
            }
            _ => Err(VALUE),
        }
    }
}

pub(super) fn scalar_function(name: &str, values: &[f64]) -> Eval<Val> {
    match (name, values) {
        ("CEILING" | "FLOOR", [value, significance]) => {
            if *value > 0.0 && *significance < 0.0 { return Err(NUM); }
            if *value != 0.0 && *significance == 0.0 && name == "FLOOR" { return Err(DIV0); }
            round_multiple(*value, *significance, name == "CEILING")
        }
        ("PI", []) => Ok(Val::Num(std::f64::consts::PI)),
        ("SIGN", [value]) => finite(if *value == 0.0 { 0.0 } else { value.signum() }),
        ("INT", [value]) => finite(value.floor()),
        ("TRUNC", [value]) => finite(value.trunc()),
        ("TRUNC", [value, digits]) => finite(decimal_round(*value, *digits, Rounding::TowardZero)),
        ("MOD" | "QUOTIENT", [value, divisor]) => {
            if *divisor == 0.0 { return Err(DIV0); }
            if name == "QUOTIENT" { return finite((value / divisor).trunc()); }
            let remainder = value % divisor;
            finite(if remainder == 0.0 { 0.0 } else if remainder.is_sign_negative() == divisor.is_sign_negative() { remainder } else { remainder + divisor })
        }
        ("SQRT", [value]) => finite(value.sqrt()),
        ("POWER", [value, exponent]) => super::binary_value('^', Val::Num(*value), Val::Num(*exponent)),
        ("EXP", [value]) => finite(value.exp()),
        ("LN", [value]) => finite(value.ln()),
        ("LOG10", [value]) => finite(value.log10()),
        ("LOG", [value]) => finite(value.log10()),
        ("LOG", [value, base]) => { if *value <= 0.0 || *base <= 0.0 { return Err(NUM); } if *base == 1.0 { return Err(DIV0); } finite(value.log(*base)) }
        ("SIN", [value]) => finite(value.sin()),
        ("COS", [value]) => finite(value.cos()),
        ("TAN", [value]) => finite(value.tan()),
        ("ACOS", [value]) => finite(value.acos()),
        ("ASIN", [value]) => finite(value.asin()),
        ("ATAN", [value]) => finite(value.atan()),
        ("ACOSH", [value]) => finite(value.acosh()),
        ("ASINH", [value]) => finite(value.asinh()),
        ("ATANH", [value]) => finite(value.atanh()),
        ("COSH", [value]) => finite(value.cosh()),
        ("SINH", [value]) => finite(value.sinh()),
        ("TANH", [value]) => finite(value.tanh()),
        ("DEGREES", [value]) => finite(value.to_degrees()),
        ("RADIANS", [value]) => finite(value.to_radians()),
        ("ATAN2", [x, y]) => { if *x == 0.0 && *y == 0.0 { return Err(DIV0); } finite(if *y == 0.0 { 0.0_f64.atan2(*x) } else { y.atan2(*x) }) }
        ("SEC" | "CSC" | "COT" | "SECH" | "CSCH" | "COTH", [value]) => reciprocal_trigonometry(name, *value),
        ("CEILING.MATH" | "FLOOR.MATH" | "CEILING.PRECISE" | "FLOOR.PRECISE" | "ISO.CEILING", [value, significance, mode]) => round_multiple(*value, significance.abs(), (name.starts_with("CEILING") || name == "ISO.CEILING") ^ (*value < 0.0 && *mode != 0.0)),
        _ => Err(VALUE),
    }
}

fn reciprocal_trigonometry(name: &str, value: f64) -> Eval<Val> {
    if value.abs() >= f64::from(1u32 << 27) {
        return Err(NUM);
    }
    let denominator = match name {
        "SEC" => value.cos(),
        "CSC" => value.sin(),
        "COT" => value.tan(),
        "SECH" => value.cosh(),
        "CSCH" => value.sinh(),
        "COTH" => value.tanh(),
        _ => unreachable!("recognized reciprocal trigonometric function"),
    };
    if denominator == 0.0 {
        Err(DIV0)
    } else {
        finite(denominator.recip())
    }
}

fn factorial(value: f64, doubled: bool) -> Eval<Val> {
    let (limit, step) = if doubled { (300.0, 2) } else { (170.0, 1) };
    if !value.is_finite() || value < 0.0 || value.trunc() > limit {
        return Err(NUM);
    }
    finite((1..=value as u32).rev().step_by(step).fold(1.0, |product, term| product * f64::from(term)))
}

fn arrangements(name: &str, total: f64, take: f64) -> Eval<Val> {
    if !total.is_finite() || !take.is_finite() || total < 0.0 || take < 0.0 {
        return Err(NUM);
    }
    let total = total.trunc();
    let take = take.trunc();
    match name {
        "PERMUTATIONA" => finite(total.powf(take)),
        "COMBINA" if total == 0.0 => {
            if take == 0.0 {
                Ok(Val::Num(1.0))
            } else {
                Err(NUM)
            }
        }
        "COMBINA" => combinations(total - 1.0, take),
        _ if take > total => Err(NUM),
        "COMBIN" => combinations(total - take, take),
        "PERMUT" if take <= 170.0 => finite((0..take as u32).fold(1.0, |product, offset| product * (total - f64::from(offset)))),
        _ => Err(NUM),
    }
}

fn combinations(left: f64, right: f64) -> Eval<Val> {
    let small = left.min(right);
    let large = left.max(right);
    if small > 1024.0 {
        return Err(NUM);
    }
    finite((1..=small as u32).fold(1.0, |count, index| {
        let index = f64::from(index);
        count * ((large + index) / index)
    }))
}

fn parity_round(number: f64, odd: bool) -> Eval<Val> {
    let magnitude = number.abs().ceil();
    if magnitude >= 9_007_199_254_740_992.0 && odd {
        return Err(NUM);
    }
    let increase = ((magnitude % 2.0) != 0.0) ^ odd;
    finite((magnitude + f64::from(u8::from(increase))).copysign(number))
}

fn round_multiple(value: f64, significance: f64, ceiling: bool) -> Eval<Val> {
    if significance == 0.0 {
        return Ok(Val::Num(0.0));
    }
    let quotient = value / significance;
    if quotient.abs() >= 9_007_199_254_740_992.0 {
        return finite(value);
    }
    let nearest = quotient.round();
    let exact = quotient.abs().to_bits().abs_diff(nearest.abs().to_bits()) <= 1;
    let rounded = if exact {
        nearest
    } else if ceiling {
        quotient.ceil()
    } else {
        quotient.floor()
    };
    finite(rounded * significance)
}

struct DecimalBuffer { bytes: [u8; 128], len: usize }
impl DecimalBuffer {
    fn new() -> Self { Self { bytes: [0; 128], len: 0 } }
    fn as_str(&self) -> &str { std::str::from_utf8(&self.bytes[..self.len]).expect("decimal buffer is UTF-8") }
}
impl std::fmt::Write for DecimalBuffer {
    fn write_str(&mut self, value: &str) -> std::fmt::Result {
        let end = self.len.checked_add(value.len()).ok_or(std::fmt::Error)?;
        self.bytes.get_mut(self.len..end).ok_or(std::fmt::Error)?.copy_from_slice(value.as_bytes());
        self.len = end; Ok(())
    }
}

/// 🔢 Rounds in decimal precision while preserving a finite number if the rounded value overflows.
pub(super) fn decimal_round(number: f64, digits: f64, mode: Rounding) -> f64 {
    use std::fmt::Write;
    if number == 0.0 || !number.is_finite() { return number; }
    let mut scientific = DecimalBuffer::new();
    write!(scientific, "{:e}", number.abs()).expect("finite scientific decimal fits");
    let (mantissa, exponent) = scientific.as_str().split_once('e').unwrap_or((scientific.as_str(), "0"));
    let mut significant = DecimalBuffer::new();
    for byte in mantissa.bytes().filter(u8::is_ascii_digit) { significant.bytes[significant.len] = byte; significant.len += 1; }
    let point = i128::from(exponent.parse::<i64>().unwrap_or(0)) + 1;
    let places = i128::from(digits as i64);
    let keep = point + places;
    if keep >= significant.len as i128 { return number; }
    let retained: u128 = if keep <= 0 { 0 } else { significant.as_str()[..keep as usize].parse().unwrap_or(0) };
    let increment = match mode {
        Rounding::Nearest => keep >= 0 && significant.bytes[keep as usize] >= b'5',
        Rounding::TowardZero => false,
        Rounding::AwayFromZero => significant.bytes[keep.max(0) as usize..significant.len].iter().any(|&digit| digit != b'0'),
    };
    let rounded = retained + u128::from(increment);
    if rounded == 0 { return 0.0_f64.copysign(number); }
    let mut output = DecimalBuffer::new();
    write!(output, "{rounded}e{}", -places).expect("rounded scientific decimal fits");
    match output.as_str().parse::<f64>() {
        Ok(result) if result.is_finite() => result.copysign(number),
        _ => number,
    }
}

#[cfg(test)]
#[path = "🧪️tests/decimal-round.rs"]
mod decimal_round_tests;
