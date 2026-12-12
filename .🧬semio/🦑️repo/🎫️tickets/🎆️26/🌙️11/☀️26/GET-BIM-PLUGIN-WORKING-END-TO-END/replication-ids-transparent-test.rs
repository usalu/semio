#[test]
fn identifier_scalar_wire_agrees_with_serde() {
    use semio_framework_value::{DslValue, FromValue, ToValue};
    use serde::{de::DeserializeOwned, Serialize};
    fn check<T: FromValue + ToValue + Serialize + DeserializeOwned + std::fmt::Debug + PartialEq>(rows: &[serde_json::Value]) {
        for row in rows {
            let input = row["input"].clone();
            let accepted = row["accepted"].as_bool().unwrap();
            let own = T::from_value(DslValue::from(&input));
            let reference = serde_json::from_value::<T>(input.clone());
            assert_eq!(own.is_ok(), accepted, "first-party {}", row["name"]);
            assert_eq!(reference.is_ok(), accepted, "serde {}", row["name"]);
            if let (Ok(own), Ok(reference)) = (own, reference) {
                assert_eq!(own, reference);
                assert_eq!(own.to_value(), DslValue::from(&input));
                assert_eq!(serde_json::to_value(&own).unwrap(), input);
            }
        }
    }
    let fixture: serde_json::Value = serde_json::from_str(include_str!("transparent.json")).unwrap();
    let rows = fixture["cases"].as_array().unwrap();
    check::<MutationId>(rows);
    check::<ActorId>(rows);
    check::<ArtifactId>(rows);
    check::<SchemaId>(rows);
}
