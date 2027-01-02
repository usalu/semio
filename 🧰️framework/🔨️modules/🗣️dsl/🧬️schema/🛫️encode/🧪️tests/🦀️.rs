use super::FieldProjectionView;
use semio_framework_value::paged::PagedUtf8;
use semio_framework_value_paged_text::paged_text::TextReadCursor;
use std::task::Poll;

#[test]
fn paged_intrinsic_text_lends_every_original_byte_in_bounded_windows() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("paged-text.json")).unwrap();
    let window = fixture["window"].as_u64().unwrap() as usize;
    for case in fixture["cases"].as_array().unwrap() {
        let expected = case["fragment"].as_str().unwrap().repeat(case["repeat"].as_u64().unwrap() as usize);
        let owner = PagedUtf8::<8192>::try_from_str(&expected).unwrap();
        let FieldProjectionView::IntrinsicTextSource(view) = FieldProjectionView::intrinsic_paged_text(&owner) else { panic!("expected a paged intrinsic source") };
        assert_eq!(view.len(), expected.len());
        let mut cursor = TextReadCursor::default();
        let mut output = Vec::new();
        let mut buffer = vec![0; window];
        while output.len() < expected.len() {
            match cursor.copy_step(view, output.len(), &mut buffer).unwrap() {
                Poll::Pending => {},
                Poll::Ready(count) => { assert!(count > 0 && count <= window); output.extend_from_slice(&buffer[..count]); }
            }
        }
        assert_eq!(output, expected.as_bytes());
    }
}


#[test]
fn projection_work_bounds_preserve_owner_structure() {
    use crate::DslField;
    type Map = std::collections::BTreeMap<String, String>;
    let per_item = u64::from(usize::BITS) + 1;
    assert_eq!(<Map as DslField>::projection_work_bound(&[]).unwrap(), 1);
    assert_eq!(<Map as DslField>::projection_work_bound(&[3]).unwrap(), 4 * per_item + 1);
    assert_eq!(<Map as DslField>::projection_key_work_bound(&[], 3).unwrap(), 4 * per_item);
    assert_eq!(<Map as DslField>::projection_key_work_bound(&[], usize::MAX).is_err(), usize::BITS == 64);
    assert_eq!(<Vec<String> as DslField>::projection_work_bound(&[3]).unwrap(), 2);
    assert_eq!(<Option<String> as DslField>::projection_work_bound(&[0, 0]).unwrap(), 2);
    assert!(<Option<String> as DslField>::projection_work_bound(&[1]).is_err());
    assert_eq!(super::maximum_projection_work_bound([Err(super::projection_path_error()), Ok(4), Ok(2)]).unwrap(), 4);
    assert!(super::maximum_projection_work_bound([Err(super::projection_path_error())]).is_err());
    assert!(super::add_projection_work_bound(u64::MAX, Ok(1)).is_err());
}


#[test]
fn mixed_variant_key_bound_skips_known_scalar_path() {
    use crate::DslField;
    type Map = std::collections::BTreeMap<String, String>;
    let scalar = <String as DslField>::projection_key_work_bound(&[], 3);
    assert_eq!(scalar.as_ref().unwrap_err(), &super::projection_path_error());
    let map = <Map as DslField>::projection_key_work_bound(&[], 3);
    let expected = 4 * (u64::from(usize::BITS) + 1);
    assert_eq!(super::maximum_projection_work_bound([scalar, map]).unwrap(), expected);
    let unknown = semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner, "unknown owner");
    assert_eq!(super::maximum_projection_work_bound([Err(unknown.clone()), Ok(expected)]).unwrap_err(), unknown);
}

#[test]
fn nested_sequence_projection_work_matches_paths() {
    use crate::DslField;
    type Grid = Vec<Vec<String>>;
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("projection-work.json")).unwrap();
    for row in rows {
        let path: Vec<usize> = serde_json::from_value(row["path"].clone()).unwrap();
        assert_eq!(Grid::projection_work_bound(&path).ok(), row["work"].as_u64());
        assert_eq!(Grid::projection_key_work_bound(&path, 0).ok(), row["key"].as_u64());
    }
    type Rows = Vec<std::collections::BTreeMap<String, String>>;
    let cost = u64::from(usize::BITS) + 1;
    assert_eq!(Rows::projection_key_work_bound(&[2], 3).unwrap(), 1 + 4 * cost);
}

#[path = "canonical-pack.rs"]
mod canonical_pack;
