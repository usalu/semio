//! 🧮️ Pure attribute values: comparison, classing and colour-blind-safe colours. Law: `../🧪️tests/🧫️fixtures`.

use std::cmp::Ordering;

/// 🎨️ The Okabe-Ito colours of up to eight categories, told apart with every common colour vision.
pub const CATEGORY_COLORS: [&str; 8] = ["#e69f00", "#56b4e9", "#009e73", "#f0e442", "#0072b2", "#d55e00", "#cc79a7", "#999999"];
/// 🌈️ The anchors of the sequential viridis ramp, low to high.
const RAMP_ANCHORS: [[u8; 3]; 9] = [[68, 1, 84], [72, 40, 120], [62, 73, 137], [49, 104, 142], [38, 130, 142], [31, 158, 137], [53, 183, 121], [109, 206, 89], [253, 231, 37]];
/// 🔢️ The fewest and most classes of a numeric colouring.
pub const CLASSES: std::ops::RangeInclusive<u32> = 2..=9;

/// 🧾️ One scalar attribute value.
#[derive(Clone, Debug, PartialEq)]
pub enum Attribute {
    Number(f64),
    Flag(bool),
    Text(String),
}

/// 🔢️ The number `text` spells; a leading zero before another digit keeps it text, as a postal code is.
pub fn number_of(text: &str) -> Option<f64> {
    let text = text.trim();
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text).as_bytes();
    if digits.len() > 1 && digits[0] == b'0' && digits[1].is_ascii_digit() {
        return None;
    }
    text.parse::<f64>().ok().filter(|number| number.is_finite())
}

/// 🔘️ The yes/no reading of `text` in either language.
pub fn flag_of(text: &str) -> Option<bool> {
    match text.trim().to_lowercase().as_str() {
        "true" | "yes" | "ja" => Some(true),
        "false" | "no" | "nein" => Some(false),
        _ => None,
    }
}

impl Attribute {
    /// 🔢️ The value as a number, `None` for yes/no and text that spells none.
    pub fn number(&self) -> Option<f64> {
        match self {
            Self::Number(number) => Some(*number),
            Self::Text(text) => number_of(text),
            Self::Flag(_) => None,
        }
    }

    /// 🔤️ The value as written text.
    pub fn text(&self) -> String {
        match self {
            Self::Number(number) => number.to_string(),
            Self::Flag(flag) => flag.to_string(),
            Self::Text(text) => text.clone(),
        }
    }

    /// ↕️ Numbers by size before everything else in dictionary order.
    pub fn order(&self, other: &Self) -> Ordering {
        match (self.number(), other.number()) {
            (Some(left), Some(right)) => left.total_cmp(&right),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => dictionary_key(&self.text()).cmp(&dictionary_key(&other.text())).then_with(|| self.text().cmp(&other.text())),
        }
    }
}

/// 🔤️ The text as a dictionary files it: lower case, Latin letters without their accents, ß as ss (DIN 5007-1).
pub fn dictionary_key(text: &str) -> String {
    let mut key = String::with_capacity(text.len());
    for letter in text.chars().flat_map(char::to_lowercase) {
        key.push_str(match letter {
            'à'..='å' | 'ā' | 'ă' | 'ą' => "a",
            'æ' => "ae",
            'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
            'ď' | 'đ' | 'ð' => "d",
            'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
            'ĝ' | 'ğ' | 'ġ' | 'ģ' => "g",
            'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
            'ĺ' | 'ļ' | 'ľ' | 'ł' => "l",
            'ñ' | 'ń' | 'ņ' | 'ň' => "n",
            'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
            'œ' => "oe",
            'ŕ' | 'ŗ' | 'ř' => "r",
            'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => "s",
            'ß' => "ss",
            'ţ' | 'ť' | 'ț' => "t",
            'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
            'ý' | 'ÿ' => "y",
            'ź' | 'ż' | 'ž' => "z",
            '\u{300}'..='\u{36f}' => "",
            other => {
                key.push(other);
                continue;
            }
        });
    }
    key
}

/// 🔍️ A comparison of one attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operator {
    Equals,
    NotEquals,
    Contains,
    Less,
    Greater,
    Exists,
}

impl Operator {
    pub const ALL: [(Self, &'static str, &'static str, &'static str); 6] = [
        (Self::Equals, "equals", "Equals", "Ist gleich"),
        (Self::NotEquals, "notEquals", "Does not equal", "Ist ungleich"),
        (Self::Contains, "contains", "Contains", "Enthält"),
        (Self::Less, "less", "Less than", "Kleiner als"),
        (Self::Greater, "greater", "Greater than", "Größer als"),
        (Self::Exists, "exists", "Exists", "Vorhanden"),
    ];

    /// 🔎️ The operator named `id`.
    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.iter().find(|entry| entry.1 == id).map(|entry| entry.0)
    }

    /// ✅️ Whether `query` is a usable right-hand side.
    pub fn admits(self, query: &str) -> bool {
        match self {
            Self::Exists => true,
            Self::Less | Self::Greater => number_of(query).is_some(),
            Self::Contains => !query.is_empty(),
            Self::Equals | Self::NotEquals => true,
        }
    }

    /// ⚖️ Whether a feature holding `value` (`None`: without the attribute) matches `query`; only `Exists` asks about
    /// absent values, all others need one.
    pub fn matches(self, value: Option<&Attribute>, query: &str) -> bool {
        let Some(value) = value else { return false };
        let numbers = value.number().zip(number_of(query));
        let equals = || match value {
            Attribute::Flag(flag) => flag_of(query) == Some(*flag),
            _ => numbers.map_or_else(|| value.text().to_lowercase() == query.to_lowercase(), |(left, right)| left == right),
        };
        match self {
            Self::Exists => true,
            Self::Equals => equals(),
            Self::NotEquals => !equals(),
            Self::Contains => value.text().to_lowercase().contains(&query.to_lowercase()),
            Self::Less => numbers.is_some_and(|(left, right)| left < right),
            Self::Greater => numbers.is_some_and(|(left, right)| left > right),
        }
    }
}

/// ✂️ The `classes - 1` thresholds cutting the range of `values` into equally wide classes.
pub fn equal_interval_thresholds(values: &[f64], classes: u32) -> Vec<f64> {
    let Some(first) = values.first().copied() else { return Vec::new() };
    let (low, high) = values.iter().fold((first, first), |(low, high), value| (low.min(*value), high.max(*value)));
    let cuts = f64::from(classes) - 1.0;
    (0..classes - 1).map(|index| (f64::from(index + 1) * high - (f64::from(index) - cuts) * low) / (cuts + 1.0)).collect()
}

/// ✂️ The `classes - 1` thresholds cutting `values` into classes of about equally many (linear quantiles).
pub fn quantile_thresholds(values: &[f64], classes: u32) -> Vec<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let Some(last) = sorted.len().checked_sub(1) else { return Vec::new() };
    (1..classes)
        .map(|index| {
            let place = last as f64 * (f64::from(index) / f64::from(classes));
            let below = place.floor() as usize;
            let above = sorted[(below + 1).min(last)];
            sorted[below] + (above - sorted[below]) * (place - below as f64)
        })
        .collect()
}

/// 🗃️ The class of `value`: how many thresholds it reaches.
pub fn class_of(value: f64, thresholds: &[f64]) -> usize {
    thresholds.iter().filter(|threshold| value >= **threshold).count()
}

/// 🌈️ The colour of class `index` of `classes` on the sequential ramp.
pub fn ramp_color(index: usize, classes: u32) -> String {
    let place = index as f64 / f64::from((classes - 1).max(1)) * (RAMP_ANCHORS.len() - 1) as f64;
    let below = (place.floor() as usize).min(RAMP_ANCHORS.len() - 2);
    let share = place - below as f64;
    let channel = |at: usize| (f64::from(RAMP_ANCHORS[below][at]) + (f64::from(RAMP_ANCHORS[below + 1][at]) - f64::from(RAMP_ANCHORS[below][at])) * share).round() as u8;
    format!("#{:02x}{:02x}{:02x}", channel(0), channel(1), channel(2))
}

/// 🏷️ The distinct written values in ascending order, `None` when there are more than the palette holds.
pub fn categories(values: &[Attribute]) -> Option<Vec<String>> {
    let mut sorted: Vec<&Attribute> = values.iter().collect();
    sorted.sort_by(|left, right| left.order(right));
    let mut distinct: Vec<String> = Vec::new();
    for text in sorted.iter().map(|value| value.text()) {
        if !distinct.contains(&text) {
            if distinct.len() == CATEGORY_COLORS.len() {
                return None;
            }
            distinct.push(text);
        }
    }
    Some(distinct)
}
