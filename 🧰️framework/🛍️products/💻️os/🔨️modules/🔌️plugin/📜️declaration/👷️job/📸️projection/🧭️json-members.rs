//! 🧭️ Constant-work member access to one owned JSON projection.

use semio_framework_pack_json::{Object, Value};

#[derive(Clone, Copy)]
pub struct JsonMemberProjection<'a> {
    object: &'a Object,
}

impl<'a> JsonMemberProjection<'a> {
    /// 🪞️ Borrows the object already produced by the paid JSON session.
    pub fn new(value: &'a Value) -> Option<Self> {
        Some(Self { object: value.as_object()? })
    }

    /// 📏️ Reports the available ordinals.
    pub fn len(self) -> usize { self.object.len() }

    /// 🕳️ Reports whether this exact object contains any members.
    pub fn is_empty(self) -> bool { self.object.is_empty() }

    /// 📍️ Borrows one member without moving or copying its key or value.
    pub fn member_at(self, ordinal: usize) -> Option<(&'a str, &'a Value)> {
        self.object.member_at(ordinal)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_pack_json::{JsonMemberPolicy, parse};

    #[test]
    fn original_ordinals_match_shared_fixture() {
        let cases = parse(include_str!("🧪️tests/members.json"), JsonMemberPolicy::Reject).unwrap();
        for row in cases.as_array().unwrap() {
            let projected = JsonMemberProjection::new(row.get("value").unwrap());
            let expected = row.get("members").unwrap().as_array();
            match (projected, expected) {
                (Some(projection), Some(members)) => {
                    assert_eq!(projection.len(), members.len());
                    assert_eq!(projection.is_empty(), members.is_empty());
                    for (ordinal, expected) in members.iter().enumerate() {
                        let entry = expected.as_array().unwrap();
                        let (key, value) = projection.member_at(ordinal).unwrap();
                        assert_eq!(Some(key), entry[0].as_str());
                        assert_eq!(value, &entry[1]);
                    }
                    assert!(projection.member_at(members.len()).is_none());
                }
                (None, None) => {}
                _ => panic!("member projection changed the JSON root kind"),
            }
        }
    }
}
