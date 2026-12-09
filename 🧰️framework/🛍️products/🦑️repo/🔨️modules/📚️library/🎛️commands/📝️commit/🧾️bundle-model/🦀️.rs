//! 🧾️ The bundle commit model: scopes, day sections, delta sums and the spellings of the markers.

pub const FIREWORK: &str = "🎆\u{FE0F}";
pub const MOON: &str = "🌙\u{FE0F}";
pub const SUN: &str = "☀\u{FE0F}";
pub const FLAG: &str = "🚩\u{FE0F}";
pub const MERGE: &str = "🔀\u{FE0F}";
pub const METRIC: &str = "📊\u{FE0F}metric";
pub const CLOCK: &str = "⏰\u{FE0F}";
pub const WATCH: &str = "⌚\u{FE0F}";
pub const TIMER: &str = "⏱\u{FE0F}";

/// 📅️ One day section of a bundle with its bullets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DateSection {
    pub date_line: String,
    pub bullets: Vec<String>,
}

/// 📦️ One bundle scope with its day sections.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bundle {
    pub label: String,
    pub dates: Vec<DateSection>,
}

/// ➕️ Added, removed and edited line or byte counters.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Delta {
    pub added: i64,
    pub removed: i64,
    pub edited: i64,
}

impl Delta {
    /// 🟰️ Sum of added, edited and removed.
    pub fn total(&self) -> i64 {
        self.added + self.edited + self.removed
    }
    /// ➕️ Adds another sum.
    pub fn plus(&self, other: &Delta) -> Delta {
        Delta { added: self.added + other.added, removed: self.removed + other.removed, edited: self.edited + other.edited }
    }
}

fn digits(text: &str, count: usize) -> Option<&str> {
    let head = text.get(..count)?;
    head.bytes().all(|b| b.is_ascii_digit()).then_some(head)
}

/// 🎆️ Byte length of a `🎆️YY🌙️MM☀️DD` day at the start of `text`.
pub fn day_len(text: &str) -> Option<usize> {
    let mut rest = text.strip_prefix(FIREWORK)?;
    let mut length = FIREWORK.len();
    for (index, marker) in [MOON, SUN].iter().enumerate() {
        digits(rest, 2)?;
        rest = rest[2..].strip_prefix(marker)?;
        length += 2 + marker.len();
        let _ = index;
    }
    digits(rest, 2)?;
    Some(length + 2)
}

/// 🔎️ The first day anywhere in `text`.
pub fn find_day(text: &str) -> Option<&str> {
    text.char_indices().find_map(|(index, _)| day_len(&text[index..]).map(|len| &text[index..index + len]))
}

/// 🔀️ The day epoch of a bundle subject `<anything><day>🔀️`.
pub fn wip_subject_epoch(subject: &str) -> Option<&str> {
    let epoch = subject.strip_suffix(MERGE)?;
    let suffix = FIREWORK.len() + MOON.len() + SUN.len() + 6;
    let start = epoch.len().checked_sub(suffix)?;
    if start == 0 || !epoch.is_char_boundary(start) || day_len(&epoch[start..]) != Some(suffix) || epoch[..start].contains(['\n', '\r']) {
        return None;
    }
    Some(epoch)
}

/// 📅️ Whether a whole line is one day section line.
pub fn is_date_section(line: &str) -> bool {
    day_len(line) == Some(line.len())
}
