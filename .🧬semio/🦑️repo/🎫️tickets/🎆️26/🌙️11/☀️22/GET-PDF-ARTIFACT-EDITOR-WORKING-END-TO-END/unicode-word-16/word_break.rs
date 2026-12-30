use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Property {
    Other, ALetter, CR, DoubleQuote, Extend, ExtendNumLet, Format, HebrewLetter,
    Katakana, LF, MidLetter, MidNum, MidNumLet, Newline, Numeric, RegionalIndicator,
    SingleQuote, WSegSpace, ZWJ,
}
use Property::*;

impl FromStr for Property {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "ALetter" => ALetter, "CR" => CR, "Double_Quote" => DoubleQuote,
            "Extend" => Extend, "ExtendNumLet" => ExtendNumLet, "Format" => Format,
            "Hebrew_Letter" => HebrewLetter, "Katakana" => Katakana, "LF" => LF,
            "MidLetter" => MidLetter, "MidNum" => MidNum, "MidNumLet" => MidNumLet,
            "Newline" => Newline, "Numeric" => Numeric, "Regional_Indicator" => RegionalIndicator,
            "Single_Quote" => SingleQuote, "WSegSpace" => WSegSpace, "ZWJ" => ZWJ,
            _ => return Err(()),
        })
    }
}

#[derive(Clone, Copy)]
struct Range { start: u32, end: u32, property: Property }

fn ranges(source: &str, select: Option<&str>) -> Vec<Range> {
    let mut result = Vec::new();
    for line in source.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() { continue; }
        let (span, name) = line.split_once(';').expect("property record");
        let name = name.trim();
        if select.is_some_and(|s| s != name) { continue; }
        let property = if select.is_some() { Other } else { name.parse().expect("property name") };
        let (first, last) = span.trim().split_once("..").unwrap_or((span.trim(), span.trim()));
        let start = u32::from_str_radix(first, 16).expect("range start");
        let end = u32::from_str_radix(last, 16).expect("range end");
        assert!(start <= end && end <= 0x10ffff);
        result.push(Range { start, end, property });
    }
    result.sort_unstable_by_key(|r| r.start);
    assert!(result.windows(2).all(|p| p[0].end < p[1].start));
    result
}

fn lookup(ranges: &[Range], scalar: u32) -> Option<Property> {
    let index = ranges.partition_point(|range| range.start <= scalar);
    index.checked_sub(1).and_then(|i| (scalar <= ranges[i].end).then_some(ranges[i].property))
}

/// 🔤 Unicode 16 default word-break property tables, independent of locale.
pub struct WordBreaker { word: Vec<Range>, pictographic: Vec<Range> }

impl WordBreaker {
    /// 📚 Load the pinned Unicode Character Database property files.
    pub fn new() -> Self {
        Self {
            word: ranges(include_str!("WordBreakProperty.txt"), None),
            pictographic: ranges(include_str!("emoji-data.txt"), Some("Extended_Pictographic")),
        }
    }

    /// 📍 Return default word boundaries as UTF-8 byte offsets, including both ends.
    pub fn boundaries(&self, text: &str) -> Vec<usize> {
        let chars: Vec<_> = text.char_indices().map(|(offset, c)| {
            (offset, lookup(&self.word, c as u32).unwrap_or(Other), lookup(&self.pictographic, c as u32).is_some())
        }).collect();
        let n = chars.len();
        if n == 0 { return vec![0]; }
        let mut previous = vec![None; n];
        let mut next = vec![None; n];
        let mut ri = vec![0usize; n];
        let mut last = None;
        let mut count = 0;
        for i in 0..n {
            previous[i] = last;
            if !ignored(chars[i].1) {
                count = if chars[i].1 == RegionalIndicator { count + 1 } else { 0 };
                ri[i] = count;
                last = Some(i);
            }
        }
        last = None;
        for i in (0..n).rev() {
            next[i] = last;
            if !ignored(chars[i].1) { last = Some(i); }
        }
        let mut result = vec![0];
        for i in 1..n {
            let raw_left = chars[i - 1].1;
            let right = chars[i].1;
            let breaks = if raw_left == CR && right == LF { false }
            else if newline(raw_left) || newline(right) { true }
            else if raw_left == ZWJ && chars[i].2 { false }
            else if raw_left == WSegSpace && right == WSegSpace { false }
            else if ignored(right) { false }
            else if let Some(left_index) = previous[i] {
                let left = chars[left_index].1;
                let before = previous[left_index].map(|j| chars[j].1).unwrap_or(Other);
                let after = next[i].map(|j| chars[j].1).unwrap_or(Other);
                !(ah(left) && ah(right)
                    || ah(left) && mid_letter(right) && ah(after)
                    || ah(before) && mid_letter(left) && ah(right)
                    || left == HebrewLetter && right == SingleQuote
                    || left == HebrewLetter && right == DoubleQuote && after == HebrewLetter
                    || before == HebrewLetter && left == DoubleQuote && right == HebrewLetter
                    || left == Numeric && right == Numeric
                    || ah(left) && right == Numeric
                    || left == Numeric && ah(right)
                    || before == Numeric && mid_num(left) && right == Numeric
                    || left == Numeric && mid_num(right) && after == Numeric
                    || left == Katakana && right == Katakana
                    || ext_left(left) && right == ExtendNumLet
                    || left == ExtendNumLet && ext_right(right)
                    || left == RegionalIndicator && right == RegionalIndicator && ri[left_index] % 2 == 1)
            } else { true };
            if breaks { result.push(chars[i].0); }
        }
        result.push(text.len());
        result
    }
}

fn ignored(p: Property) -> bool { matches!(p, Extend | Format | ZWJ) }
fn newline(p: Property) -> bool { matches!(p, CR | LF | Newline) }
fn ah(p: Property) -> bool { matches!(p, ALetter | HebrewLetter) }
fn mid_letter(p: Property) -> bool { matches!(p, MidLetter | MidNumLet | SingleQuote) }
fn mid_num(p: Property) -> bool { matches!(p, MidNum | MidNumLet | SingleQuote) }
fn ext_left(p: Property) -> bool { ah(p) || matches!(p, Numeric | Katakana | ExtendNumLet) }
fn ext_right(p: Property) -> bool { ah(p) || matches!(p, Numeric | Katakana) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_16_word_break_test() {
        let breaker = WordBreaker::new();
        let mut count = 0;
        let mut failures = Vec::new();
        for (number, line) in include_str!("WordBreakTest.txt").lines().enumerate() {
            let source = line.split('#').next().unwrap().trim();
            if source.is_empty() { continue; }
            let mut text = String::new();
            let mut expected = Vec::new();
            for (i, token) in source.split_whitespace().enumerate() {
                if i % 2 == 0 {
                    match token { "÷" => expected.push(text.len()), "×" => (), _ => panic!("invalid marker") }
                } else {
                    let code = u32::from_str_radix(token, 16).unwrap();
                    text.push(char::from_u32(code).unwrap());
                }
            }
            let actual = breaker.boundaries(&text);
            count += 1;
            if actual != expected { failures.push((number + 1, expected, actual)); }
        }
        assert_eq!(count, 1826);
        assert!(failures.is_empty(), "{} failures: {:?}", failures.len(), failures);
    }

    #[test]
    fn empty_and_multibyte_offsets() {
        let breaker = WordBreaker::new();
        assert_eq!(breaker.boundaries(""), vec![0]);
        assert_eq!(breaker.boundaries("é a"), vec![0, 2, 3, 4]);
        assert_eq!(breaker.boundaries("a\u{200d}\u{2701}"), vec![0, 7]);
    }

    #[test]
    fn regional_indicator_parity_and_long_ignored_runs() {
        let breaker = WordBreaker::new();
        let flags = "🇨🇭🇩🇪🇫";
        assert_eq!(breaker.boundaries(flags), vec![0, 8, 16, 20]);
        let text = format!("a{}b", "\u{0308}".repeat(100_000));
        assert_eq!(breaker.boundaries(&text), vec![0, text.len()]);
        assert_eq!(breaker.boundaries("a.b 12,34 אב\"ג"), vec![0, 3, 4, 9, 10, 17]);
    }

}
