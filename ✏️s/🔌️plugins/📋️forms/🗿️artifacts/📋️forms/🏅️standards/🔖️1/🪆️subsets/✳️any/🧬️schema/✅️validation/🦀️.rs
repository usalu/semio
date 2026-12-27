//! ✅️ First-party answer validation for authoring previews and durable submissions; the Rust twin of the sibling `🟦️.ts`.
use crate::{FormQuestion, FormStep};
use semio_framework_value::{DslValue, Number};
use super::value::number_order;
use crate::playbook::PlaybookValues;

#[path = "🔤️pattern/🦀️.rs"]
pub mod pattern;

pub const FORMS_TEXT_MAX_LENGTH: u32 = 100_000;
pub const FORMS_FILE_MAX_BYTES: usize = 4_194_304;
pub const FORMS_FILE_NAME_MAX_LENGTH: usize = 255;
pub const FORMS_MEDIA_TYPE_MAX_LENGTH: usize = 127;
pub const FORMS_SIGNATURE_MAX_EXTENT: i64 = 4096;
pub const FORMS_SIGNATURE_MAX_STROKES: usize = 512;
pub const FORMS_SIGNATURE_MAX_POINTS: usize = 20_000;
pub const FORMS_RATING_DEFAULT_MAX: u32 = 5;
pub const FORMS_RATING_MAX: u32 = 10;
pub const FORMS_SCALE_DEFAULT_MIN: f64 = 0.0;
pub const FORMS_SCALE_DEFAULT_MAX: f64 = 10.0;

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase")]
pub struct FormsAnswerError {
    pub question_id: String,
    pub code: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub bound: Option<DslValue>,
}

type Refusal = Option<(&'static str, Option<DslValue>)>;

fn refuse(code: &'static str) -> Refusal {
    Some((code, None))
}

fn refuse_number(code: &'static str, bound: f64) -> Refusal {
    Some((code, Some(if bound.fract() == 0.0 && bound.abs() < 9e15 { DslValue::int(bound as i64) } else { DslValue::float(bound) })))
}

fn refuse_text(code: &'static str, bound: &str) -> Refusal {
    Some((code, Some(DslValue::String(bound.to_string()))))
}

/// 🌱️ A question starts unanswered unless it declares a default.
pub fn initial_answer(question: &FormQuestion) -> DslValue {
    question.default.clone().unwrap_or(DslValue::Null)
}

fn blank(value: &str) -> bool {
    value.chars().all(|value| value.is_whitespace() || value == '\u{feff}')
}

fn member<'a>(value: &'a DslValue, name: &str) -> Option<&'a DslValue> {
    match value {
        DslValue::Object(members) => members.iter().find(|(key, _)| key == name).map(|(_, value)| value),
        _ => None,
    }
}

fn other_text(value: &DslValue) -> Option<&str> {
    match value {
        DslValue::Object(members) if members.len() == 1 => member(value, "other").and_then(DslValue::as_str),
        _ => None,
    }
}

/// 🕳️ Whether `value` counts as no answer.
pub fn is_unanswered(question: &FormQuestion, value: &DslValue) -> bool {
    let empty = match value {
        DslValue::Null => true,
        DslValue::String(text) => blank(text),
        DslValue::Array(values) => values.is_empty(),
        DslValue::Object(values) => values.is_empty(),
        _ => false,
    };
    empty
        || match question.kind.as_str() {
            "single" => other_text(value).is_some_and(blank),
            "signature" => matches!(member(value, "strokes"), Some(DslValue::Array(strokes)) if strokes.is_empty()),
            _ => false,
        }
}

fn integer(value: Option<&DslValue>) -> Option<i64> {
    value.and_then(DslValue::as_f64).filter(|number| number.fract() == 0.0 && number.abs() <= 9e15).map(|number| number as i64)
}

fn digits(value: &str, pattern: &str) -> bool {
    value.len() == pattern.len() && value.bytes().zip(pattern.bytes()).all(|(byte, slot)| if slot == b'0' { byte.is_ascii_digit() } else { byte == slot })
}

fn valid_date(value: &str) -> bool {
    if !digits(value, "0000-00-00") {
        return false;
    }
    let year = value[..4].parse::<u32>().unwrap_or(0);
    let month = value[5..7].parse::<usize>().unwrap_or(0);
    let day = value[8..].parse::<u32>().unwrap_or(0);
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    month > 0 && month <= 12 && day > 0 && day <= days[month - 1]
}

fn valid_time(value: &str) -> bool {
    digits(value, "00:00") && value[..2].parse::<u8>().is_ok_and(|hour| hour < 24) && value[3..].parse::<u8>().is_ok_and(|minute| minute < 60)
}

fn valid_date_time(value: &str) -> bool {
    digits(value, "0000-00-00T00:00") && valid_date(&value[..10]) && valid_time(&value[11..])
}

/// 🕰️ Whether `value` is the ISO text of a `date`, `time` or `dateTime` question.
pub fn is_temporal(kind: &str, value: &str) -> bool {
    match kind {
        "date" => valid_date(value),
        "time" => valid_time(value),
        "dateTime" => valid_date_time(value),
        _ => false,
    }
}

fn spaced(value: &str) -> bool {
    value.chars().any(|value| matches!(value, '\u{0}'..='\u{20}' | '\u{7f}'..='\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}'))
}

fn valid_email(value: &str) -> bool {
    if value.chars().count() > 254 || spaced(value) {
        return false;
    }
    let Some((local, domain)) = value.split_once('@') else { return false };
    !local.is_empty() && !domain.contains('@') && domain.contains('.') && domain.split('.').all(|label| !label.is_empty())
}

fn valid_url_host(host: &str) -> bool {
    let input = host.as_bytes();
    let mut decoded = Vec::with_capacity(input.len());
    let mut index = 0;
    while index < input.len() {
        if input[index] == b'%' {
            let Some(hex) = input.get(index + 1..index + 3) else { return false };
            let Some(high) = (hex[0] as char).to_digit(16) else { return false };
            let Some(low) = (hex[1] as char).to_digit(16) else { return false };
            decoded.push((high * 16 + low) as u8);
            index += 3;
        } else {
            decoded.push(input[index]);
            index += 1;
        }
    }
    let Ok(decoded) = std::str::from_utf8(&decoded) else { return false };
    !decoded.is_empty() && decoded.chars().all(|c| c > ' ' && c != '\u{7f}' && !"#%/:<>?@[\\]^|".contains(c))
}

fn valid_url(value: &str) -> bool {
    let lower = value.to_ascii_lowercase();
    let Some(rest) = lower.strip_prefix("http://").or_else(|| lower.strip_prefix("https://")) else { return false };
    if spaced(value) {
        return false;
    }
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.rsplit('@').next().unwrap_or("");
    if host.is_empty() || host.starts_with(':') { return false; }
    let port = if host.starts_with('[') {
        let Some((address, suffix)) = host[1..].split_once(']') else { return false };
        if address.parse::<std::net::Ipv6Addr>().is_err() { return false; }
        if suffix.is_empty() { return true; }
        let Some(port) = suffix.strip_prefix(':') else { return false };
        port
    } else {
        let (name, port) = host.rsplit_once(':').map_or((host, None), |(name, port)| (name, Some(port)));
        if !valid_url_host(name) { return false; }
        let Some(port) = port else { return true };
        port
    };
    if !port.bytes().all(|byte| byte.is_ascii_digit()) { return false; }
    let significant = port.trim_start_matches('0');
    significant.is_empty() || significant.len() <= 5 && significant.parse::<u32>().is_ok_and(|number| number <= 65_535)
}

fn valid_phone(value: &str) -> bool {
    let body = value.strip_prefix('+').unwrap_or(value);
    let count = body.bytes().filter(u8::is_ascii_digit).count();
    body.bytes().all(|byte| byte.is_ascii_digit() || b" ().-/".contains(&byte)) && (5..=15).contains(&count)
}

fn text_refusal(question: &FormQuestion, value: &str) -> Refusal {
    let rules = question.rules.as_ref();
    let length = value.chars().count();
    if let Some(minimum) = rules.and_then(|rules| rules.min_length) {
        if length < minimum as usize {
            return refuse_number("tooShort", f64::from(minimum));
        }
    }
    let maximum = rules.and_then(|rules| rules.max_length).map_or(FORMS_TEXT_MAX_LENGTH, |maximum| maximum.min(FORMS_TEXT_MAX_LENGTH));
    if length > maximum as usize {
        return refuse_number("tooLong", f64::from(maximum));
    }
    let source = rules.and_then(|rules| rules.pattern.as_deref()).filter(|source| !source.is_empty())?;
    let compiled = pattern::compile_pattern(source)?;
    if compiled.matches(value) { None } else { refuse("pattern") }
}

fn finite_number(value: &DslValue) -> Option<Number> {
    let DslValue::Number(number) = value else { return None };
    (!matches!(number, Number::Float(float) if !float.is_finite())).then_some(*number)
}

fn bounds_refusal(value: Number, minimum: Option<f64>, maximum: Option<f64>) -> Refusal {
    if let Some(minimum) = minimum.filter(|minimum| !minimum.is_nan() && number_order(value, Number::Float(*minimum)).is_lt()) {
        return refuse_number("range", minimum);
    }
    maximum.filter(|maximum| !maximum.is_nan() && number_order(value, Number::Float(*maximum)).is_gt()).and_then(|maximum| refuse_number("range", maximum))
}

fn step_refusal(question: &FormQuestion, value: Number) -> Refusal {
    let step = question.step?;
    let base = question.min.unwrap_or(0.0);
    let integer = match value {
        Number::UInt(number) => Some(i128::from(number)),
        Number::Int(number) => Some(i128::from(number)),
        Number::Float(_) => None,
    };
    let limit = -(i128::MIN as f64);
    if let Some(integer) = integer.filter(|_| step.fract() == 0.0 && step > 0.0 && step < limit && base.fract() == 0.0 && base >= -limit && base < limit) {
        let divisor = step as i128;
        return if integer.rem_euclid(divisor) == (base as i128).rem_euclid(divisor) { None } else { refuse_number("step", step) };
    }
    let ticks = (value.as_f64() - base) / step;
    if !ticks.is_finite() || (ticks - ticks.round()).abs() > 1e-9 { refuse_number("step", step) } else { None }
}

/// ⭐️ The highest rating a `rating` question offers.
pub fn rating_maximum(question: &FormQuestion) -> u32 {
    (question.max.unwrap_or(f64::from(FORMS_RATING_DEFAULT_MAX)).trunc().max(1.0) as u32).min(FORMS_RATING_MAX)
}

/// 📎️ Whether a file passes the comma separated `accept` list of extensions, media types and `type/*` wildcards.
pub fn accepts_file(accept: Option<&str>, name: &str, media_type: &str) -> bool {
    let tokens: Vec<String> = accept.unwrap_or("").split(',').map(|token| token.trim().to_lowercase()).filter(|token| !token.is_empty()).collect();
    let name = name.to_lowercase();
    let media_type = media_type.to_lowercase();
    tokens.is_empty()
        || tokens.iter().any(|token| {
            if token.starts_with('.') {
                name.ends_with(token.as_str())
            } else if token.ends_with("/*") {
                media_type.starts_with(&token[..token.len() - 1])
            } else {
                media_type == *token
            }
        })
}

/// 📦️ Bytes, or the integer array the JSON transport projects them to.
fn byte_length(value: &DslValue) -> Option<usize> {
    match value {
        DslValue::Bytes(bytes) => Some(bytes.len()),
        DslValue::Array(items) => items.iter().all(|item| integer(Some(item)).is_some_and(|byte| (0..=255).contains(&byte))).then_some(items.len()),
        _ => None,
    }
}

fn file_refusal(question: &FormQuestion, value: &DslValue) -> Refusal {
    let DslValue::Object(members) = value else { return refuse("type") };
    let (4, Some(DslValue::String(name)), Some(DslValue::String(media_type)), Some(size), Some(content)) = (members.len(), member(value, "name"), member(value, "mediaType"), integer(member(value, "size")), member(value, "content").and_then(byte_length)) else { return refuse("type") };
    if content > FORMS_FILE_MAX_BYTES {
        return refuse_number("file", FORMS_FILE_MAX_BYTES as f64);
    }
    let valid = usize::try_from(size) == Ok(content) && !blank(name) && name.chars().count() <= FORMS_FILE_NAME_MAX_LENGTH && media_type.chars().count() <= FORMS_MEDIA_TYPE_MAX_LENGTH && accepts_file(question.accept.as_deref(), name, media_type);
    if valid { None } else { refuse("file") }
}

fn signature_refusal(value: &DslValue) -> Refusal {
    let extent = |name: &str| integer(member(value, name)).filter(|side| (1..=FORMS_SIGNATURE_MAX_EXTENT).contains(side));
    let (DslValue::Object(members), Some(width), Some(height), Some(DslValue::Array(strokes))) = (value, extent("width"), extent("height"), member(value, "strokes")) else { return refuse("signature") };
    if members.len() != 3 || strokes.len() > FORMS_SIGNATURE_MAX_STROKES {
        return refuse("signature");
    }
    let mut points = 0;
    for stroke in strokes {
        let DslValue::Array(coordinates) = stroke else { return refuse("signature") };
        points += coordinates.len() / 2;
        if coordinates.is_empty() || coordinates.len() % 2 != 0 || points > FORMS_SIGNATURE_MAX_POINTS {
            return refuse("signature");
        }
        if coordinates.iter().enumerate().any(|(index, coordinate)| integer(Some(coordinate)).is_none_or(|coordinate| coordinate < 0 || coordinate > if index % 2 == 0 { width } else { height })) {
            return refuse("signature");
        }
    }
    None
}

fn refusal(question: &FormQuestion, value: &DslValue) -> Refusal {
    if matches!(question.kind.as_str(), "note" | "image") {
        return None;
    }
    if is_unanswered(question, value) {
        return if question.required.unwrap_or(false) { refuse("required") } else { None };
    }
    let offered = |text: &str| question.options.iter().flatten().any(|option| option.value == text);
    let allow_other = question.allow_other.unwrap_or(false);
    match question.kind.as_str() {
        "text" | "longText" => match value {
            DslValue::String(text) => text_refusal(question, text),
            _ => refuse("type"),
        },
        kind @ ("email" | "url" | "phone") => {
            let DslValue::String(text) = value else { return refuse("type") };
            let valid = match kind {
                "email" => valid_email(text),
                "url" => valid_url(text),
                _ => valid_phone(text),
            };
            if valid { text_refusal(question, text) } else { refuse("format") }
        }
        "boolean" => match value {
            DslValue::Bool(_) => None,
            _ => refuse("type"),
        },
        "number" | "slider" => {
            let Some(number) = finite_number(value) else { return refuse("type") };
            bounds_refusal(number, question.min, question.max).or_else(|| step_refusal(question, number))
        }
        kind @ ("rating" | "scale") => {
            let Some(number) = integer(Some(value)) else { return refuse("type") };
            if kind == "rating" {
                bounds_refusal(Number::Int(number), Some(1.0), Some(f64::from(rating_maximum(question))))
            } else {
                bounds_refusal(Number::Int(number), Some(question.min.unwrap_or(FORMS_SCALE_DEFAULT_MIN)), Some(question.max.unwrap_or(FORMS_SCALE_DEFAULT_MAX)))
            }
        }
        "single" => {
            if let DslValue::String(text) = value {
                return if offered(text) { None } else { refuse("option") };
            }
            match other_text(value).filter(|_| allow_other) {
                Some(text) if text.chars().count() > FORMS_TEXT_MAX_LENGTH as usize => refuse_number("tooLong", f64::from(FORMS_TEXT_MAX_LENGTH)),
                Some(_) => None,
                None => refuse(if matches!(value, DslValue::Object(_)) { "option" } else { "type" }),
            }
        }
        "multi" => {
            let DslValue::Array(items) = value else { return refuse("type") };
            let mut selected = std::collections::HashSet::new();
            let mut others = 0;
            for item in items {
                if let DslValue::String(text) = item {
                    if !selected.insert(text) || !offered(text) {
                        return refuse("option");
                    }
                    continue;
                }
                others += 1;
                let Some(text) = other_text(item).filter(|text| allow_other && !blank(text) && others == 1) else { return refuse("option") };
                if text.chars().count() > FORMS_TEXT_MAX_LENGTH as usize {
                    return refuse_number("tooLong", f64::from(FORMS_TEXT_MAX_LENGTH));
                }
            }
            let rules = question.rules.as_ref();
            if let Some(minimum) = rules.and_then(|rules| rules.min_selected).filter(|minimum| items.len() < *minimum as usize) {
                return refuse_number("tooFew", f64::from(minimum));
            }
            rules.and_then(|rules| rules.max_selected).filter(|maximum| items.len() > *maximum as usize).and_then(|maximum| refuse_number("tooMany", f64::from(maximum)))
        }
        "ranking" => {
            let DslValue::Array(items) = value else { return refuse("type") };
            let mut ranked = std::collections::HashSet::new();
            let total = question.options.iter().flatten().count();
            if items.len() != total || items.iter().any(|item| item.as_str().is_none_or(|text| !offered(text) || !ranked.insert(text))) { refuse("ranking") } else { None }
        }
        "matrix" => {
            let DslValue::Object(members) = value else { return refuse("type") };
            let rows: std::collections::HashSet<&str> = question.rows.iter().flatten().map(|row| row.value.as_str()).collect();
            let mut answered = std::collections::HashSet::new();
            if members.iter().any(|(row, choice)| !rows.contains(row.as_str()) || !answered.insert(row.as_str()) || choice.as_str().is_none_or(|choice| !offered(choice))) {
                return refuse("matrix");
            }
            if question.required.unwrap_or(false) && answered.len() < rows.len() { refuse("required") } else { None }
        }
        kind @ ("date" | "time" | "dateTime") => {
            let DslValue::String(text) = value else { return refuse("type") };
            if !is_temporal(kind, text) {
                return refuse(if kind == "time" { "format" } else { "date" });
            }
            let rules = question.rules.as_ref();
            if let Some(earliest) = rules.and_then(|rules| rules.earliest.as_deref()).filter(|earliest| is_temporal(kind, earliest) && text.as_str() < *earliest) {
                return refuse_text("tooEarly", earliest);
            }
            rules.and_then(|rules| rules.latest.as_deref()).filter(|latest| is_temporal(kind, latest) && text.as_str() > *latest).and_then(|latest| refuse_text("tooLate", latest))
        }
        "color" => match value {
            DslValue::String(text) => if text.len() == 7 && text.starts_with('#') && text.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit) { None } else { refuse("color") },
            _ => refuse("type"),
        },
        "vector" => {
            let DslValue::Array(items) = value else { return refuse("vector") };
            if items.len() != question.fields.as_ref().map_or(0, Vec::len) || items.iter().any(|item| finite_number(item).is_none()) {
                return refuse("vector");
            }
            let numbers = || items.iter().filter_map(finite_number);
            numbers().find_map(|number| bounds_refusal(number, question.min, question.max)).or_else(|| numbers().find_map(|number| step_refusal(question, number)))
        }
        "signature" => signature_refusal(value),
        "file" => file_refusal(question, value),
        _ => match value {
            DslValue::Object(_) => None,
            _ => refuse("type"),
        },
    }
}

/// ❓️ The first refusal of `value` as the answer to `question`.
pub fn answer_error(question: &FormQuestion, value: &DslValue) -> Option<FormsAnswerError> {
    if question.kind == "calculated" { return None; }
    refusal(question, value).map(|(code, bound)| FormsAnswerError { question_id: question.id.clone(), code: code.into(), bound })
}

/// 🧩️ Whether a host that offers the extension kinds `offered` can ask a question of `kind`; every built-in kind can be asked.
pub fn is_askable(kind: &str, offered: &[String]) -> bool {
    !crate::playbook::is_extension_block_kind(kind) || offered.iter().any(|offered| offered == kind)
}

/// 📄️ The refusals of the shown questions of one page; `values` are the effective answers.
pub fn step_errors(step: &FormStep, values: &PlaybookValues) -> Vec<FormsAnswerError> {
    crate::playbook::visible_blocks(step, values).into_iter().filter_map(|question| answer_error(question, values.get(&question.id).unwrap_or(&DslValue::Null))).collect()
}

/// 🧩️ [`step_errors`] of a host that offers `offered`: a question it cannot ask never refuses anything. Availability is a property of
/// the answering host and never of stored data, so committing a response does not consult it.
pub fn step_errors_offered(step: &FormStep, values: &PlaybookValues, offered: &[String]) -> Vec<FormsAnswerError> {
    crate::playbook::visible_blocks(step, values).into_iter().filter(|question| is_askable(&question.kind, offered)).filter_map(|question| answer_error(question, values.get(&question.id).unwrap_or(&DslValue::Null))).collect()
}

/// ➡️ Whether the page may be left forwards.
pub fn can_advance(step: &FormStep, values: &PlaybookValues) -> bool {
    step_errors(step, values).is_empty()
}
