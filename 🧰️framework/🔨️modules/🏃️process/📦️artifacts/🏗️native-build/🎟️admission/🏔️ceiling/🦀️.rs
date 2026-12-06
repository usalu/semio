//! 🏔️ Reads the declared memory floor of a compile unit from the native-build admission policy.
use semio_framework_schema_validator::PatternMatcher;
use serde_json::Value;
use std::sync::LazyLock;

const SCHEMA:&str=include_str!("../🧬️schema/🔣️.json");
mod history;
pub use history::{history_files,maximum_history_bytes,peak_megabytes,HistoryError};

static POLICY:LazyLock<Value>=LazyLock::new(||{
    let mut schema:Value=serde_json::from_str(SCHEMA).expect("compile unit schema");
    schema["definitions"]["Policy"]["const"]["unitCeiling"].take()
});
static FAMILIES:LazyLock<Vec<PatternMatcher>>=LazyLock::new(||{
    POLICY["families"].as_array().expect("compile families").iter().map(|family|{
        let pattern=family["pattern"].as_str().expect("compile family pattern");
        PatternMatcher::compile(&format!("^(?:{pattern})$")).expect("compile family matcher")
    }).collect()
});

/// 📜 Confirms that the source-selected compile budget agrees with this executable.
pub fn policy_matches(schema:&Value)->bool{
    let authored=&history::SCHEMA["definitions"];
    let policy=&schema["definitions"]["Policy"]["const"];
    policy["unitCeiling"]==*POLICY && ["storeDirectory","storeFile","window","forecastSizeToleranceBasisPoints",
        "unitHistoryReadMaximumBytes","unitHistoryReadMaximumLineBytes","unitHistoryGrowthFactor"].iter()
        .all(|key|policy[*key]==authored["Policy"]["const"][*key])
        && schema["definitions"]["ObservationV1"]==authored["ObservationV1"]
}

/// 📜️ Checks observed unit history policy bytes against the authored admission registry.
pub fn registry_matches(bytes:&[u8])->bool{
    serde_json::from_slice(bytes).as_ref().is_ok_and(policy_matches)
}

/// 🎟️ Returns the exact reservation floor for a crate, target and artifact kind.
pub fn grant(unit:&str)->Option<u64>{
    let mut fields=unit.split('|');
    let name=fields.next().filter(|name|!name.is_empty())?;
    let target=fields.next().filter(|target|!target.is_empty())?;
    let budget=match fields.next()?{"final"=>"finalMegabytes","library"=>"libraryMegabytes",_=>return None};
    if fields.next().is_some(){return None;}
    let class=POLICY["workerClass"].as_str()?;
    let exact=|list:&str|POLICY[list].as_array()?.iter().find(|row|row["crate"]==name && row["target"]==target);
    let carving=exact("carving").or_else(||{
        POLICY["families"].as_array()?.iter().zip(FAMILIES.iter()).find(|(family,matcher)|family["target"]==target && matcher.is_match(name)).map(|(family,_)|family)
    });
    let listed=carving.and_then(|row|row["budgetMegabytes"].as_u64()).unwrap_or(0);
    let link=exact("finalLinks").and_then(|row|row["grantMegabytes"].as_u64()).unwrap_or(0);
    Some(POLICY["classes"][class][budget].as_u64()?.max(listed).max(link))
}

/// 📈️ Converts trusted comparable measurements into the authored variance allowance.
pub fn growth(peak:u64)->Option<u64>{
    let margin=history::SCHEMA["definitions"]["Policy"]["const"]["unitHistoryGrowthFactor"].as_f64()?;
    let value=(peak as f64*margin).ceil();
    (value.is_finite() && value<=((1u64<<53)-1) as f64).then_some(value as u64)
}
