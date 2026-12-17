//! 📐 Compare the managed cache file schema through the pinned Rust validator.
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, ValidationControl};
use serde_json::{json, Value};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let read = |file| serde_json::from_slice::<Value>(&std::fs::read(file).unwrap()).unwrap();
    let schema = read(args.next().unwrap());
    let fixture = read(args.next().unwrap());
    let schema = json!({"definitions": schema["definitions"], "$ref": "#/definitions/File"});
    let validator = OwnedJsonSchemaValidator::compile(&schema.to_string()).unwrap();
    let rows = fixture["rows"].as_array().unwrap();
    let mut observed = Vec::new();
    for row in rows {
        let mut file = row.clone();
        file["path"] = json!("out");
        file["mode"] = json!(420);
        observed.push(validator.validate_json_with_control(&file.to_string(), &ValidationControl::new(4096)).is_ok());
    }
    assert_eq!(observed, [true, true, true, false, false, false, false, false, false]);
    println!("{}", json!({"cases": observed.len(), "accepted": 3}));
}
