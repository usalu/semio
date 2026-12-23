//! 🔁️ Operators between texts and booleans, code points, URI components and Base64.

use crate::work::{boolean_value, list_value, number_value, output, refuse, text_input, text_value, Tick, Work, LIST_LIMIT, TEXT_LIMIT};
use flow_extension_sdk::authoring::{atom_of, read_items};
use neural_engine::{Atom, Dictionary, EvalError, Value};

const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// ☑️ Reads yes and no in English and German, `true` and `false`, and 1 and 0.
pub fn parse_boolean(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    let value = match text.trim().to_lowercase().as_str() {
        "true" | "yes" | "ja" | "wahr" | "1" => true,
        "false" | "no" | "nein" | "falsch" | "0" => false,
        _ => return Err(refuse(format!("{:?} is not true or false", text.chars().take(40).collect::<String>()))),
    };
    Work::new(&tick, 1, async move { Ok(output("boolean", boolean_value(value))) })
}

/// 🆔️ Lists the Unicode code points.
pub fn code_points(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    Work::new(&tick.clone(), text.len(), async move {
        let mut codes = Vec::new();
        for character in text.chars() {
            if codes.len() == LIST_LIMIT {
                return Err(refuse("the result has more than 100000 items"));
            }
            codes.push(number_value(f64::from(u32::from(character))));
            tick.advance(character.len_utf8()).await;
        }
        Ok(output("codes", list_value(codes)))
    })
}

fn code_point(index: usize, item: &Value) -> Result<char, EvalError> {
    let number = atom_of(item).and_then(Atom::as_f64).filter(|number| number.fract() == 0.0 && (0.0..=1_114_111.0).contains(number));
    let code = number.and_then(|number| char::from_u32(number as u32));
    code.ok_or_else(|| refuse(format!("item {index} of codes is not a code point")))
}

/// 🔤️ Writes the characters of Unicode code points.
pub fn from_code_points(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    let text = read_items(input, "codes")?.into_iter().enumerate().map(|(index, item)| code_point(index, item)).collect::<Result<String, _>>()?;
    Work::new(&tick.clone(), text.len(), async move {
        tick.advance(text.len()).await;
        Ok(output("text", text_value(text)))
    })
}

fn convert(input: &Dictionary, tick: Tick, map: fn(&str) -> Result<String, EvalError>) -> Result<Work, EvalError> {
    let text = text_input(input, "text")?;
    if text.len() > TEXT_LIMIT {
        return Err(refuse("text is longer than 4 MiB"));
    }
    Work::new(&tick.clone(), text.len(), async move {
        tick.advance(text.len()).await;
        Ok(output("textOut", text_value(map(&text)?)))
    })
}

fn uri_encoded(text: &str) -> Result<String, EvalError> {
    let mut result = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            result.push(char::from(byte));
        } else {
            result.push('%');
            result.extend([byte >> 4, byte & 15].map(|half| char::from(b"0123456789ABCDEF"[usize::from(half)])));
        }
    }
    Ok(result)
}

fn uri_decoded(text: &str) -> Result<String, EvalError> {
    let mut bytes = Vec::with_capacity(text.len());
    let source = text.as_bytes();
    let mut at = 0;
    while at < source.len() {
        if source[at] == b'%' {
            let half = |offset: usize| source.get(at + offset).and_then(|&byte| char::from(byte).to_digit(16));
            let (Some(high), Some(low)) = (half(1), half(2)) else { return Err(refuse(format!("incomplete % escape at byte {}", at + 1))) };
            bytes.push((high * 16 + low) as u8);
            at += 3;
        } else {
            bytes.push(source[at]);
            at += 1;
        }
    }
    String::from_utf8(bytes).map_err(|_| refuse("the escaped bytes are not UTF-8"))
}

fn base64_encoded(text: &str) -> Result<String, EvalError> {
    let mut result = String::with_capacity(text.len().div_ceil(3) * 4);
    for chunk in text.as_bytes().chunks(3) {
        let bits = chunk.iter().enumerate().fold(0u32, |bits, (index, &byte)| bits | u32::from(byte) << (16 - 8 * index));
        for index in 0..4 {
            result.push(if index <= chunk.len() { char::from(BASE64[(bits >> (18 - 6 * index) & 63) as usize]) } else { '=' });
        }
    }
    Ok(result)
}

fn base64_decoded(text: &str) -> Result<String, EvalError> {
    let refusal = || refuse("text is not Base64");
    let compact: Vec<u8> = text.bytes().filter(|byte| !byte.is_ascii_whitespace()).collect();
    let padding = compact.iter().rev().take_while(|&&byte| byte == b'=').count();
    let body = &compact[..compact.len() - padding];
    if padding > 2 || (padding > 0 && compact.len() % 4 != 0) || body.len() % 4 == 1 {
        return Err(refusal());
    }
    let mut bytes = Vec::with_capacity(body.len() * 3 / 4);
    let (mut bits, mut held) = (0u32, 0u32);
    for &byte in body {
        let value = BASE64.iter().position(|&known| known == byte).ok_or_else(refusal)?;
        bits = (bits << 6 | value as u32) & 0xff_ffff;
        held += 6;
        if held >= 8 {
            held -= 8;
            bytes.push((bits >> held) as u8);
        }
    }
    String::from_utf8(bytes).map_err(|_| refuse("the decoded bytes are not UTF-8"))
}

/// 🌐️ Escapes a text for one component of a URI.
pub fn encode_uri(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    convert(input, tick, uri_encoded)
}

/// 🔓️ Resolves the escapes of a URI component.
pub fn decode_uri(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    convert(input, tick, uri_decoded)
}

/// 📦️ Writes the UTF-8 bytes of a text as Base64.
pub fn encode_base64(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    convert(input, tick, base64_encoded)
}

/// 📭️ Reads a text from Base64.
pub fn decode_base64(input: &Dictionary, tick: Tick) -> Result<Work, EvalError> {
    convert(input, tick, base64_decoded)
}
