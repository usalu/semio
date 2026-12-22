//! ⚙️ Converts worksheet-radix representations and evaluates bitwise worksheet operations.

use super::{finite, Calc, Eval, Expr, Val, NUM, VALUE};

mod convert;
mod bessel;

const MAX_BITS: u64 = (1 << 48) - 1;

impl Calc<'_> {
    pub(super) fn engineering_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let value = |position| self.argument(home, arguments, position);
        let number = |position| value(position)?.number();
        let optional = |position: usize, default| arguments.get(position).and_then(Option::as_ref).map_or(Ok(default), |expression| self.scalar(home, expression)?.number());
        match (name, arguments.len()) {
            ("BESSELI" | "BESSELJ" | "BESSELK" | "BESSELY", _) => self.bessel_function(home, name, arguments),
            ("CONVERT", 3) => {
                let (Val::Text(from), Val::Text(to)) = (value(1)?, value(2)?) else { return Err(VALUE) };
                convert::convert(number(0)?, &from, &to)
            }
            ("BITAND" | "BITOR" | "BITXOR", 2) => {
                let left = unsigned_bits(number(0)?)?;
                let right = unsigned_bits(number(1)?)?;
                let result = match name {
                    "BITAND" => left & right,
                    "BITOR" => left | right,
                    _ => left ^ right,
                };
                Ok(Val::Num(result as f64))
            }
            ("BITLSHIFT" | "BITRSHIFT", 2) => {
                let digits = unsigned_bits(number(0)?)?;
                let offset = number(1)?.trunc();
                if offset.abs() > 53.0 {
                    return Err(NUM);
                }
                let offset = offset as i32;
                let amount = offset.unsigned_abs();
                let left = (name == "BITLSHIFT") ^ (offset < 0);
                let result = if left {
                    u128::from(digits) << amount
                } else {
                    u128::from(digits >> amount)
                };
                Ok(Val::Num(result as f64))
            }
            ("BASE", 2 | 3) => {
                let number_to_format = number(0)?.trunc();
                if !(0.0..9_007_199_254_740_992.0).contains(&number_to_format) {
                    return Err(NUM);
                }
                let radix = radix(number(1)?)?;
                let width = optional(2, 0.0)?.trunc();
                if !(0.0..=255.0).contains(&width) {
                    return Err(NUM);
                }
                Ok(Val::Text(base_representation(number_to_format as u64, radix, width as usize)))
            }
            ("DECIMAL", 2) => {
                let text = value(0)?.text();
                let radix = radix(number(1)?)?;
                if text.is_empty() || text.len() > 255 {
                    return Err(NUM);
                }
                let result = text.chars().try_fold(0.0_f64, |current, digit| {
                    let digit = digit.to_digit(radix).ok_or(NUM)?;
                    Ok(current.mul_add(f64::from(radix), f64::from(digit)))
                })?;
                finite(result)
            }
            ("DELTA" | "GESTEP", 1 | 2) => {
                let left = number(0)?;
                let right = optional(1, 0.0)?;
                let matches = if name == "DELTA" { left == right } else { left >= right };
                Ok(Val::Num(f64::from(u8::from(matches))))
            }
            _ => {
                let (from, to) = name.split_once('2').ok_or(VALUE)?;
                let value = if from == "DEC" {
                    let number = number(0)?.trunc();
                    if !(-549_755_813_888.0..=549_755_813_887.0).contains(&number) {
                        return Err(NUM);
                    }
                    number as i64
                } else {
                    parse_fixed(&value(0)?.text(), Base::named(from).ok_or(VALUE)?)?
                };
                if to == "DEC" {
                    if arguments.len() != 1 {
                        return Err(VALUE);
                    }
                    return Ok(Val::Num(value as f64));
                }
                if !(1..=2).contains(&arguments.len()) {
                    return Err(VALUE);
                }
                let target = Base::named(to).ok_or(VALUE)?;
                let half = 1_i64 << (target.bits - 1);
                if !(-half..half).contains(&value) {
                    return Err(NUM);
                }
                if value < 0 {
                    let encoded = (value + (half << 1)) as u64;
                    return Ok(Val::Text(base_representation(encoded, target.radix, 10)));
                }
                let width = optional(1, 0.0)?.trunc();
                if !(0.0..=10.0).contains(&width) {
                    return Err(NUM);
                }
                let text = base_representation(value as u64, target.radix, width as usize);
                if arguments.get(1).is_some_and(Option::is_some) && text.len() > width as usize {
                    return Err(NUM);
                }
                Ok(Val::Text(text))
            }
        }
    }
}

struct Base {
    radix: u32,
    bits: u32,
}

impl Base {
    fn named(name: &str) -> Option<Self> {
        match name {
            "BIN" => Some(Self { radix: 2, bits: 10 }),
            "OCT" => Some(Self { radix: 8, bits: 30 }),
            "HEX" => Some(Self { radix: 16, bits: 40 }),
            _ => None,
        }
    }
}

fn parse_fixed(text: &str, source: Base) -> Eval<i64> {
    if text.is_empty() || text.len() > 10 || !text.chars().all(|digit| digit.is_digit(source.radix)) {
        return Err(NUM);
    }
    let raw = i64::from_str_radix(text, source.radix).map_err(|_| NUM)?;
    let sign = 1_i64 << (source.bits - 1);
    Ok(if raw >= sign { raw - (sign << 1) } else { raw })
}

fn radix(value: f64) -> Eval<u32> {
    let value = value.trunc();
    if (2.0..=36.0).contains(&value) {
        Ok(value as u32)
    } else {
        Err(NUM)
    }
}

fn unsigned_bits(value: f64) -> Eval<u64> {
    let value = value.trunc();
    if (0.0..=MAX_BITS as f64).contains(&value) {
        Ok(value as u64)
    } else {
        Err(NUM)
    }
}

fn base_representation(mut value: u64, radix: u32, width: usize) -> String {
    const DIGITS: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let radix = u64::from(radix);
    let mut reversed = Vec::new();
    loop {
        reversed.push(DIGITS[(value % radix) as usize]);
        value /= radix;
        if value == 0 {
            break;
        }
    }
    reversed.resize(width.max(reversed.len()), b'0');
    reversed.into_iter().rev().map(char::from).collect()
}
