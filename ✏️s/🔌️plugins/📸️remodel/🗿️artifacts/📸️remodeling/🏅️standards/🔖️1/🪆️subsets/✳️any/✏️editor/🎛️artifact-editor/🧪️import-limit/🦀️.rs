//! 🧪️ The picking verbs stage a whole camera file and refuse the first chunk of a larger one.
use super::*;
use semio_framework::kernel::{ImportStaging, IMPORT_ARGUMENT_CHUNK, IMPORT_ARGUMENT_CHUNK_COUNT, IMPORT_ARGUMENT_NAME, IMPORT_ARGUMENT_PAYLOAD, IMPORT_CHUNK_BYTES, IMPORT_STAGING_MAXIMUM_BYTES};
use semio_framework_value::DslValue;

fn first_chunk(count: usize) -> DslValue {
    DslValue::Object(vec![
        (IMPORT_ARGUMENT_CHUNK_COUNT.into(), semio_framework_value::ToValue::to_value(&count)),
        (IMPORT_ARGUMENT_CHUNK.into(), semio_framework_value::ToValue::to_value(&0usize)),
        (IMPORT_ARGUMENT_PAYLOAD.into(), DslValue::String("x".repeat(IMPORT_CHUNK_BYTES))),
        (IMPORT_ARGUMENT_NAME.into(), DslValue::String("photo.jpg".into())),
    ])
}

#[test]
fn a_file_at_the_shell_limit_is_admitted_and_a_larger_one_is_refused() {
    let fixture: semio_framework_value::serde_json::Value = semio_framework_value::serde_json::from_str(include_str!("🔣️.json")).expect("fixture");
    let chunks = fixture["chunks"].as_u64().expect("chunks") as usize;
    let actions = |key: &str| fixture[key].as_array().expect("actions").iter().map(|action| action.as_str().expect("action").to_string()).collect::<Vec<_>>();
    for action in actions("actions") {
        let maximum = <RemodelingPlayApp as ArtifactEditor>::import_maximum_bytes(&action);
        assert_eq!(maximum, chunks * IMPORT_CHUNK_BYTES, "{action}");
        assert!(ImportStaging::default().admit_args(Some(&first_chunk(chunks)), maximum).is_ok(), "{action} at the limit");
        let refusal = ImportStaging::default().admit_args(Some(&first_chunk(chunks + 1)), maximum).err().expect("over the limit");
        assert_eq!(refusal.code(), fixture["refusalCode"].as_str().expect("code"), "{action}");
    }
    for action in actions("defaultActions") {
        assert_eq!(<RemodelingPlayApp as ArtifactEditor>::import_maximum_bytes(&action), IMPORT_STAGING_MAXIMUM_BYTES, "{action}");
    }
}
