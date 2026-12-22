//! 🔤 Canonical Windows-1252 worksheet character conversion.
use super::{Calc, Eval, Expr, Val, VALUE};

const EXTENDED: [u32; 32] = [
    0x20ac,0x81,0x201a,0x192,0x201e,0x2026,0x2020,0x2021,
    0x2c6,0x2030,0x160,0x2039,0x152,0x8d,0x17d,0x8f,
    0x90,0x2018,0x2019,0x201c,0x201d,0x2022,0x2013,0x2014,
    0x2dc,0x2122,0x161,0x203a,0x153,0x9d,0x17e,0x178,
];

fn decode(byte: u8) -> char {
    char::from_u32(if (128..160).contains(&byte) { EXTENDED[usize::from(byte - 128)] } else { u32::from(byte) }).expect("valid code point")
}

fn encode(ch: char) -> u8 {
    let code = u32::from(ch);
    if code < 128 || (160..=255).contains(&code) { return code as u8; }
    EXTENDED.iter().position(|candidate| *candidate == code).map_or(b'?', |position| position as u8 + 128)
}

impl Calc<'_> {
    pub(super) fn char_code_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 1 { return Err(VALUE); }
        let value = self.argument(home, arguments, 0)?;
        if name == "CHAR" {
            let number = value.number()?.trunc();
            if !(1.0..=255.0).contains(&number) { return Err(VALUE); }
            Ok(Val::Text(decode(number as u8).to_string()))
        } else {
            let text = value.text();
            Ok(Val::Num(f64::from(encode(text.chars().next().ok_or(VALUE)?))))
        }
    }
}
