use crate::outline::*;

#[semio_framework_async_macros::async_test]
async fn outline_field_count_matches_section_outline_length() {
    let outline = Din18599Outline::compute(&Din18599Snapshot::default());
    assert_eq!(outline.field_count as usize, outline.section_outline.len());
}

#[semio_framework_async_macros::async_test]
async fn outline_is_deterministic() {
    let snapshot = Din18599Snapshot::default();
    assert_eq!(Din18599Outline::compute(&snapshot), Din18599Outline::compute(&snapshot));
}

#[test]
fn outline_counts_outside_the_schema_limits_are_refused() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    let outline = Din18599Outline::compute(&Din18599Snapshot::default());
    let with = |field: &str, count: DslValue| {
        let DslValue::Object(mut entries) = outline.to_value() else { panic!("the outline is an object") };
        entries.iter_mut().find(|(key, _)| key == field).unwrap().1 = count;
        Din18599Outline::from_value(DslValue::Object(entries))
    };
    for field in ["fieldCount", "entryCount"] {
        assert!(with(field, DslValue::uint(4294967295)).is_ok(), "{field}");
        for refused in [DslValue::int(-1), DslValue::uint(4294967296), DslValue::float(1.5)] {
            assert!(with(field, refused.clone()).is_err(), "{field} {refused:?}");
        }
    }
}
