//! 🧊️ The world corners of a placed oriented region against the committed fixture, whose independent oracle is three.js
//! (`🧬️schema/🧪️tests/🧩️suite/🟦️.ts`).

use semio_framework_pack_json::{parse, to_dsl_value, JsonMemberPolicy};
use semio_framework_value::{DslValue, FromValue};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{Placement, RegionBox};

/// 📄️ The committed placement, region and world corners.
const FIXTURE: &str = include_str!("../../../../../../🧪️tests/🧫️fixtures/🧊️region-corners/🔣️.json");

/// 🔎️ One member of the fixture, decoded.
fn member<T: FromValue>(document: &DslValue, name: &str) -> T {
    let DslValue::Object(fields) = document else { panic!("the fixture is an object") };
    let value = fields.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone()).unwrap_or_else(|| panic!("the fixture states {name}"));
    T::from_value(value).unwrap_or_else(|error| panic!("{name} decodes: {error:?}"))
}

/// 📐️ Every corner of the region lands where the oracle puts it.
#[test]
fn world_corners_match_the_oracle() {
    let document = to_dsl_value(&parse(FIXTURE, JsonMemberPolicy::Reject).expect("the fixture parses"));
    let corners = member::<RegionBox>(&document, "region").world_corners(&member::<Placement>(&document, "placement"));
    let expected: Vec<[f64; 3]> = member(&document, "corners");
    assert_eq!(expected.len(), corners.len());
    for (corner, expected) in corners.iter().zip(expected) {
        for axis in 0..3 {
            assert!((corner[axis] - expected[axis]).abs() < 1e-9, "{corner:?} differs from {expected:?}");
        }
    }
}
