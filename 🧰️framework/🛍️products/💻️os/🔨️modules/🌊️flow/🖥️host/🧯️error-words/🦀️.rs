//! 🧯️ Words a failure of the engine in the language of the canvas, from the code and arguments the failure carries.
//! @see ./🧪️tests/🧫️fixtures/🔣️.json

use neural_engine::{Atom, Dictionary, Value};
use semio_framework_pack_json::{self as json, Value as Json};

const WORDS: &str = include_str!("🔣️.json");

/// 🗣️ The sentence of `fault` in `locale`; `None` for a language without words. A code without words has the generic sentence.
pub fn flow_error_text(fault: &Dictionary, locale: &str) -> Option<String> {
    let words = json::parse(WORDS, json::JsonMemberPolicy::Reject).ok()?;
    sentence(&words, fault, locale)
}

/// 🧩️ Fills the template of one code; a cause without a code keeps the words it came with.
fn sentence(words: &Json, fault: &Dictionary, locale: &str) -> Option<String> {
    let argument = |name: &str| fault.get(name).and_then(Value::as_atom).and_then(Atom::as_str);
    let Some(code) = argument("code") else { return argument("text").map(str::to_string) };
    let entry = words.get("codes").and_then(|codes| codes.get(code)).or_else(|| words.get("unknown"))?;
    let mut pieces = entry.get(locale)?.as_str()?.split('{');
    let mut filled = pieces.next().unwrap_or_default().to_string();
    for piece in pieces {
        let Some((name, rest)) = piece.split_once('}') else { continue };
        match name {
            "cause" => filled.push_str(&fault.get(name).and_then(Value::as_dictionary).and_then(|cause| sentence(words, cause, locale)).unwrap_or_default()),
            _ => filled.push_str(argument(name).unwrap_or_default()),
        }
        filled.push_str(rest);
    }
    Some(filled)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
