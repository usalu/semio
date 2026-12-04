//! 📥️ Decodes bounded results from the registered tool owner.

use semio_framework_schema_validator::OwnedJsonSchemaValidator;
use serde_json::Value;
use std::sync::LazyLock;
use std::time::Duration;

const SCHEMA:&str=include_str!("🔣️.json");
static CAPTURE:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("registered tool capture schema"));
static RESULT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||OwnedJsonSchemaValidator::compile(SCHEMA).expect("registered tool result"));

/// 📏️ Returns the maximum envelope bytes and physical tool execution window.
pub fn limits()->(usize,Duration){
    let policy=&CAPTURE["definitions"]["Limits"]["const"];
    (policy["maximumMultiplexedBytes"].as_u64().unwrap() as usize,Duration::from_millis(policy["executionMilliseconds"].as_u64().unwrap()))
}

/// 🧾️ Reads a settled tool's status and diagnostics from its owned capture.
pub fn decode(bytes:&[u8])->Result<(bool,String),i32>{
    let text=std::str::from_utf8(bytes).map_err(|_|2)?;
    RESULT.validate_json(text).map_err(|_|2)?;
    let value:Value=serde_json::from_str(text).map_err(|_|2)?;
    if value["signal"].is_string(){return Err(super::CANCELLED);}
    let status=value["status"].as_u64().ok_or(2)?;
    let mut output=value["stdout"].as_str().ok_or(2)?.to_owned();
    output.push_str(value["stderr"].as_str().ok_or(2)?);
    Ok((status==0,output))
}
