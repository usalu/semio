use crate::record_schema;
use serde_json::{Value,json};
use std::sync::LazyLock;

static WARDEN:LazyLock<Value>=LazyLock::new(||
    serde_json::from_str(include_str!("../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json"))
        .expect("authored Warden schema"));

pub(super) fn decode(bytes:&[u8],complete:bool,limit:usize)->Option<Value>{
    if !complete || bytes.len()>limit {return None;}
    let report=serde_json::from_slice(bytes).ok()?;
    record_schema::validates(&report,&WARDEN["definitions"]["PressureHistory"],&WARDEN).then_some(report)
}

pub(super) fn unavailable()->Value{
    json!({"version":1,"state":"native-unavailable"})
}
