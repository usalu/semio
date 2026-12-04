//! 🗺️ Differential laws for the compiler’s uniform string-map path.

use crate::{OwnedJsonSchemaValidator, SchemaError, ValidationControl};

#[test]
fn compiled_string_maps_preserve_the_general_walk_verdict_and_resource_counts() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/string-map.json")).unwrap();
    let mut general = fixture["schema"].clone();
    general["additionalProperties"]["description"] = "Generic schema walk".into();
    let direct = OwnedJsonSchemaValidator::compile(&fixture["schema"].to_string()).unwrap();
    let previous = OwnedJsonSchemaValidator::compile(&general.to_string()).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let value = row["value"].to_string();
        let check = |validator: &OwnedJsonSchemaValidator, nodes| {
            validator.validate_json_with_control(&value, &ValidationControl::new(nodes))
                .map(|report|report.visited_nodes).map_err(|error| error.to_string())
        };
        assert_eq!(check(&direct, 100).is_ok(),row["valid"].as_bool().unwrap(),"{value}");
        for nodes in [1,2,100] {
            assert_eq!(check(&direct,nodes),check(&previous,nodes),"{value}");
        }
        let cancelled = ValidationControl::new(100);
        cancelled.cancel();
        assert!(matches!(direct.validate_json_with_control(&value,&cancelled),Err(SchemaError::Cancelled)));
    }
}

