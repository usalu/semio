//! 🧪️ Geometry media admission retains source identity, lexical bytes and allocation backing.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;

fn grant(copy: usize) -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 64, maximum_copy_bytes: copy, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 }
}

fn from_row(row: &serde_json::Value) -> ArtifactReservedToolInput {
    let source = row["json"].as_str().unwrap();
    let json = source.repeat(row["repeat"].as_u64().unwrap_or(1) as usize);
    let schema = row["schema"].as_str().unwrap().to_owned();
    let payload = if row["kind"] == "structured" {
        MediaPayload::Structured { schema, json }
    } else {
        MediaPayload::Intrinsic { schema, value: semio_framework_value::DslValue::Null }
    };
    ArtifactReservedToolInput::Media {
        port: row["port"].as_str().unwrap().to_owned(),
        media: Media {
            media_type: MediaType {
                class: if row["class"] == "kit" { MediaClass::Kit } else { MediaClass::ThreeD },
                form: if row["form"] == "type" { MediaForm::Type } else { MediaForm::Kit },
            },
            payload,
        },
    }
}

fn cases() -> serde_json::Value { serde_json::from_str(include_str!("🔣️.json")).unwrap() }

#[test]
fn geometry_media_checks_exact_class_form_schema_and_extent() {
    for row in cases().as_array().unwrap() {
        let input = from_row(row);
        assert_eq!(geometry_media_text(&input).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn geometry_media_moves_original_utf8_only_on_its_funded_source() {
    let rows = cases();
    let row = &rows[0];
    let mut input = from_row(row);
    let before = geometry_media_text(&input).unwrap();
    let (pointer, capacity) = (before.as_ptr(), before.capacity());
    let mut bytes = None;
    let stock = grant(1 << 20);
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(907), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let mut foreign = OriginalJobFixtureCaller::admit(OperationId(907), Generation(1), stock, || Some(0), u64::MAX, 1_000_000);
    let binding = caller.refreshed_turn(grant(65536), |cx| Ok(OriginalSourceBinding::borrow(cx))).unwrap();
    foreign.refreshed_turn(grant(65536), |cx| {
        assert!(place_geometry_media_bytes(cx, binding, &mut input, &mut bytes).is_err());
        Ok(())
    }).unwrap();
    caller.refreshed_turn(grant(0), |cx| {
        assert!(!place_geometry_media_bytes(cx, binding, &mut input, &mut bytes)?);
        Ok(())
    }).unwrap();
    assert_eq!(geometry_media_text(&input).unwrap().as_ptr(), pointer);
    for _ in 0..64 {
        if caller.refreshed_turn(grant(65536), |cx| place_geometry_media_bytes(cx, binding, &mut input, &mut bytes)).unwrap() { break; }
    }
    let staged = bytes.as_ref().expect("funded transfer");
    assert_eq!(staged.as_ptr(), pointer);
    assert_eq!(staged.capacity(), capacity);
    assert_eq!(staged.as_slice(), row["json"].as_str().unwrap().as_bytes());
    assert!(geometry_media_text(&input).is_err());

    let mut owner = super::super::owner::GeometryWireOwner::default();
    foreign.refreshed_turn(grant(65536), |cx| {
        assert!(owner.capture_media_bytes(cx, binding, &mut bytes).is_err());
        Ok(())
    }).unwrap();
    for _ in 0..64 {
        if caller.refreshed_turn(grant(65536), |cx| owner.capture_media_bytes(cx, binding, &mut bytes)).unwrap() { break; }
    }
    assert!(bytes.is_none());

    owner.begin_close();
    for _ in 0..64 {
        let step = caller.refreshed_turn(grant(65536), |cx| owner.return_media_source(cx, binding, 4096, &mut bytes)).unwrap();
        match step {
            super::super::owner::GeometrySourceReturnStep::Returned => break,
            super::super::owner::GeometrySourceReturnStep::Pending => {}
            other => panic!("raw media return selected unexpected native turn {other:?}"),
        }
    }
    let returned = bytes.expect("cancelled source returns its original bytes");
    assert_eq!(returned.as_ptr(), pointer);
    assert_eq!(returned.as_slice(), row["json"].as_str().unwrap().as_bytes());
    assert!(owner.terminal_is_empty());
    foreign.retire(grant(65536));
    caller.retire(grant(65536));
}
