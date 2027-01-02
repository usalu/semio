//! 🔢️ Exact values of the Part-21 codec: the decimal real, the value tree and the instance record. See [`super`].

use super::*;

//#region 🔖️Value
/// 🔢️ Exact logical STEP real: decimal coefficient/scale plus an optional base-10 exponent.
#[derive(Clone, Debug, PartialEq, Eq, value_derive::ToValue, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields )]
pub struct Part21Decimal {
    pub negative: bool,
    pub coefficient: String,
    pub scale: u32,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub exponent: Option<i32>,
}

impl Part21Decimal {
    pub fn parse(text: &str) -> Result<Self, String> {
        let (negative, unsigned) = match text.as_bytes().first() {
            Some(b'-') => (true, &text[1..]),
            Some(b'+') => (false, &text[1..]),
            _ => (false, text),
        };
        let (mantissa, exponent) = match unsigned.find(['E', 'e']) {
            Some(index) => (&unsigned[..index], Some(unsigned[index + 1..].parse::<i32>().map_err(|e| e.to_string())?)),
            None => (unsigned, None),
        };
        let (integer, fraction) = mantissa.split_once('.').ok_or_else(|| format!("STEP real requires decimal point: {text:?}"))?;
        if integer.is_empty() || !integer.bytes().all(|b| b.is_ascii_digit()) || !fraction.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("invalid STEP real: {text:?}"));
        }
        Ok(Self { negative, coefficient: format!("{integer}{fraction}"), scale: fraction.len() as u32, exponent })
    }

    pub fn from_f64(value: f64) -> Self {
        let text = format!("{value}");
        let normalized = if text.contains('.') || text.contains('e') || text.contains('E') { text } else { format!("{text}.") };
        Self::parse(&normalized).expect("finite f64 has valid STEP decimal form")
    }

    /// 🧮️ Converts the logical decimal directly without materializing scale padding.
    pub fn to_f64(&self) -> Option<f64> {
        if !self.coefficient.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
        let sign = if self.negative { "-" } else { "" };
        let coefficient = if self.coefficient.is_empty() { "0" } else { &self.coefficient };
        let exponent = i64::from(self.exponent.unwrap_or(0)) - i64::from(self.scale);
        format!("{sign}{coefficient}e{exponent}").parse().ok()
    }
}

impl From<f64> for Part21Decimal {
    fn from(value: f64) -> Self {
        Self::from_f64(value)
    }
}

impl fmt::Display for Part21Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.negative {
            f.write_char('-')?;
        }
        let scale = self.scale as usize;
        if scale >= self.coefficient.len() {
            f.write_str("0.")?;
            for _ in 0..scale.saturating_sub(self.coefficient.len()) {
                f.write_char('0')?;
            }
            f.write_str(&self.coefficient)?;
        } else {
            let split = self.coefficient.len() - scale;
            f.write_str(&self.coefficient[..split])?;
            f.write_char('.')?;
            f.write_str(&self.coefficient[split..])?;
        }
        if let Some(exponent) = self.exponent {
            write!(f, "E{exponent}")?;
        }
        Ok(())
    }
}

/// 🔤️ A single typed value in Part-21 argument-list syntax.
#[derive(Clone, Debug, PartialEq,semio_framework_value::RetainedClone,semio_framework_value::RetireOwned)]
pub enum Part21Value {
    Ref(u64),
    Str(String),
    Binary(String),
    Enum(String),
    Int(i64),
    Real(Part21Decimal),
    List(Vec<Part21Value>),
    /// 🏷️ A "defined type" wrapper appearing as an argument, e.g. `IFCLENGTHMEASURE(3000.)`.
    Typed {
        name: String,
        items: Vec<Part21Value>,
    },
    Unset,
    Derived,
}

/// 🧮️ Recognizes canonical STEP binary content: unused high bits followed by uppercase hexadecimal digits.
pub fn is_part21_binary(value: &str) -> bool {
    let bytes = value.as_bytes();
    let Some(&(unused @ b'0'..=b'3')) = bytes.first() else { return false; };
    if bytes.len() == 1 { return unused == b'0'; }
    if !bytes[1..].iter().all(|value| value.is_ascii_digit() || (b'A'..=b'F').contains(value)) { return false; }
    let first = if bytes[1].is_ascii_digit() { bytes[1] - b'0' } else { bytes[1] - b'A' + 10 };
    first < (1u8 << (4 - (unused - b'0')))
}

impl Part21Value {
    pub fn as_ref_id(&self) -> Option<u64> {
        if let Part21Value::Ref(id) = self {
            Some(*id)
        } else {
            None
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Part21Value::Str(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }
    pub fn as_enum(&self) -> Option<&str> {
        if let Part21Value::Enum(s) = self {
            Some(s.as_str())
        } else {
            None
        }
    }
    pub fn as_real(&self) -> Option<f64> {
        match self {
            Part21Value::Real(r) => r.to_f64(),
            Part21Value::Int(i) => Some(*i as f64),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[Part21Value]> {
        if let Part21Value::List(items) = self {
            Some(items.as_slice())
        } else {
            None
        }
    }
    pub fn as_typed(&self) -> Option<(&str, &[Part21Value])> {
        if let Part21Value::Typed { name, items } = self {
            Some((name.as_str(), items.as_slice()))
        } else {
            None
        }
    }
    pub fn is_unset(&self) -> bool {
        matches!(self, Part21Value::Unset)
    }
}
//#endregion 🔖️Value

//#region 🔖️Instance
/// 🧩️ One `#N = TYPE(args...)` line, or `#N = (TYPE1(...) TYPE2(...))` for a complex instance —
/// every `(type_name, args)` pair is kept, nothing about a multi-type instance is dropped.
#[derive(Clone, Debug, PartialEq, Default, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
pub struct Part21Instance {
    pub id: u64,
    pub entities: Vec<(String, Vec<Part21Value>)>,
}

impl Part21Instance {
    pub fn entity(&self, type_name: &str) -> Option<&Vec<Part21Value>> {
        self.entities.iter().find(|(name, _)| name.eq_ignore_ascii_case(type_name)).map(|(_, args)| args)
    }
    pub fn primary(&self) -> Option<(&str, &Vec<Part21Value>)> {
        self.entities.first().map(|(name, args)| (name.as_str(), args))
    }
    pub fn is_type(&self, type_name: &str) -> bool {
        self.entities.iter().any(|(name, _)| name.eq_ignore_ascii_case(type_name))
    }
}
//#endregion 🔖️Instance
