//! 📄️ Exact numeric admission for a browser preview page offset.

/// 🔢️ Admits a finite, nonnegative, exactly representable browser integer.
pub fn page_offset(value: f64) -> Option<u64> {
    (value.is_finite() && value >= 0.0 && value <= 9_007_199_254_740_991.0 && value.fract() == 0.0).then_some(value as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_offset_uses_fixture() {
        let fixture = semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        for case in fixture.get("cases").unwrap().as_array().unwrap() {
            let value = case.get("offset").unwrap().as_f64().unwrap();
            assert_eq!(page_offset(value).is_some(), case.get("accepted").unwrap().as_bool().unwrap());
        }
        for value in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] { assert!(page_offset(value).is_none()); }
    }
}
