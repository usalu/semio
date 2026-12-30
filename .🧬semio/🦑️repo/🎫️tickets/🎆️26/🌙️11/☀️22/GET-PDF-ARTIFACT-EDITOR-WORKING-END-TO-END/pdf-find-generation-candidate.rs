use std::num::NonZeroU64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FindGeneration(NonZeroU64);

impl FindGeneration {
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        if bytes.is_empty() || bytes[0] == b'0' || !bytes.iter().all(u8::is_ascii_digit) {
            return None;
        }
        NonZeroU64::new(text.parse().ok()?).map(Self)
    }

    pub fn next(previous: u64) -> Option<Self> {
        previous.checked_add(1).and_then(NonZeroU64::new).map(Self)
    }

    pub fn value(self) -> u64 {
        self.0.get()
    }

    pub fn payload(self) -> String {
        format!(r#"{{"generation":"{}"}}"#, self.value())
    }
}

pub fn serialize_continuation(argument: Option<&str>) -> Option<String> {
    Some(FindGeneration::parse(argument?)?.payload())
}

pub fn continuation_is_current(argument: Option<&str>, current: u64) -> bool {
    argument.and_then(FindGeneration::parse).is_some_and(|generation| generation.value() == current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_decimal_u64_and_payload() {
        for (text, value) in [("1", 1), ("42", 42), ("18446744073709551615", u64::MAX)] {
            let generation = FindGeneration::parse(text).unwrap();
            assert_eq!(generation.value(), value);
            println!("WIRE {}", generation.payload());
            assert_eq!(serialize_continuation(Some(text)).unwrap(), format!(r#"{{"generation":"{text}"}}"#));
        }
    }

    #[test]
    fn missing_malformed_or_overflowed_never_serialize() {
        for text in [None, Some(""), Some("0"), Some("01"), Some("-1"), Some("+1"), Some(" 1"), Some("1 "), Some("1.0"), Some("١"), Some("18446744073709551616")] {
            assert_eq!(serialize_continuation(text), None);
            assert!(!continuation_is_current(text, 1));
        }
        assert_eq!(FindGeneration::next(u64::MAX), None);
    }

    #[test]
    fn earlier_query_and_case_effects_stop_before_scan() {
        let first = FindGeneration::next(0).unwrap();
        let second = FindGeneration::next(first.value()).unwrap();
        let third = FindGeneration::next(second.value()).unwrap();
        let toggled = FindGeneration::next(third.value()).unwrap();
        let mut scans = 0;
        for generation in [first, second, third, toggled] {
            if continuation_is_current(Some(&generation.value().to_string()), toggled.value()) {
                scans += 1;
            }
        }
        assert_eq!(scans, 1);
    }
}
