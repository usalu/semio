//! 📒️ Reads the comparable compiler measurements from the authored unit cadence.
use semio_framework_schema_validator::{OwnedJsonSchemaValidator,JsonBufferBounds,parse_bounded_buffer};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::LazyLock;

pub(super) static SCHEMA:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("../📒️learned-peaks/🧬️schema/🔣️.json")).expect("learned peaks schema"));
static OBSERVATION:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    OwnedJsonSchemaValidator::compile(&SCHEMA["definitions"]["ObservationV1"].to_string()).expect("compiler observation schema")
});

/// 🧷️ The `ObservationV1` of the shape before the resident and charged peaks were recorded apart: a complete row of it is dropped as a miss, like `olderObservationShapeV1`.
static OLDER_OBSERVATION:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    let mut older=SCHEMA["definitions"]["ObservationV1"].clone();
    let gone=["peakChargedBytes","pressured"];
    older["required"]=Value::Array(older["required"].as_array().expect("observation required").iter().filter(|name|!gone.iter().any(|g|name.as_str()==Some(g))).cloned().collect());
    older["properties"].as_object_mut().expect("observation properties").retain(|name,_|!gone.contains(&name.as_str()));
    OwnedJsonSchemaValidator::compile(&older.to_string()).expect("older compiler observation schema")
});

pub(super) fn setting(name:&str)->&'static Value {&SCHEMA["definitions"]["LearnedPeaksPolicyV1"]["const"][name]}

/// 📏️ Bounds an optional physical history observation before any ledger parsing.
pub fn maximum_history_bytes()->u64 {setting("unitHistoryReadMaximumBytes").as_u64().expect("compiler history byte bound")}

/// 📂️ Names the ordinary machine-local and compiler component ledgers beneath the existing Rust partition.
pub fn history_files()->[String;2] {
    let directory=setting("storeDirectory").as_str().expect("unit telemetry directory");
    let file=setting("storeFile").as_str().expect("unit telemetry file");
    let platform=match std::env::consts::OS {"macos"=>"darwin","windows"=>"win32",other=>other};
    let architecture=match std::env::consts::ARCH {"aarch64"=>"arm64","x86_64"=>"x64","x86"=>"ia32",other=>other};
    [format!("components/{directory}/{file}"),format!("components/{directory}/units-{platform}-{architecture}.jsonl")]
}

/// 🚦️ Differentiates an interrupted observation from a malformed optional ledger.
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
pub enum HistoryError{ Invalid,Cancelled }

fn parse_key(key:&str)->Option<(&str,&str)> {
    let mut fields=key.split('|');
    let (_,name)=fields.next()?.split_once('@')?;
    let target=fields.next()?;
    fields.next()?;
    fields.next()?;
    (!name.is_empty()&&!target.is_empty()&&fields.next().is_none()).then_some((name,target))
}

struct Reading {peak:u64,lines:Option<u64>}

/// 📈️ Projects the largest comparable peak of this crate and target, with exact newline/refinement rules.
pub fn peak_megabytes(bytes:&[u8],unit:&str,cancelled:&dyn Fn()->bool)->Result<Option<u64>,HistoryError> {
    let mut spec=unit.split('|');
    let (Some(crate_name),Some(target),Some("final"|"library"),None)=(spec.next(),spec.next(),spec.next(),spec.next()) else {
        return Err(HistoryError::Invalid)
    };
    if crate_name.is_empty()||target.is_empty()||bytes.len() as u64>maximum_history_bytes(){return Err(HistoryError::Invalid);}
    let line_maximum=setting("unitHistoryReadMaximumLineBytes").as_u64().expect("compiler history line bound") as usize;
    let window=setting("window").as_u64().expect("compiler history window") as usize;
    let tolerance=setting("forecastSizeToleranceBasisPoints").as_f64().expect("compiler size tolerance");
    let mut history:BTreeMap<String,BTreeMap<u64,Reading>>=BTreeMap::new();
    let mut lines=bytes.split(|byte|*byte==b'\n').peekable();
    while let Some(line)=lines.next(){
        if cancelled(){return Err(HistoryError::Cancelled);}
        if lines.peek().is_none(){break;}
        if line.len()>line_maximum{return Err(HistoryError::Invalid);}
        let Ok(line)=std::str::from_utf8(line) else {continue;};
        let parsed=parse_bounded_buffer(line,JsonBufferBounds::for_bytes(line_maximum),cancelled);
        let Ok(row)=parsed else {
            if cancelled(){return Err(HistoryError::Cancelled);}
            continue
        };
        if OLDER_OBSERVATION.validate_value(&row).is_ok(){continue;}
        OBSERVATION.validate_value(&row).map_err(|_|HistoryError::Invalid)?;
        let key=row["key"].as_str().ok_or(HistoryError::Invalid)?;
        if parse_key(key)!=Some((crate_name,target)){continue;}
        let recent=history.entry(key.to_string()).or_default();
        let at=row["atMs"].as_u64().ok_or(HistoryError::Invalid)?;
        let peak=row["peakRssBytes"].as_u64().ok_or(HistoryError::Invalid)?;
        recent.insert(at,Reading{peak,lines:row["lines"].as_u64()});
        if recent.len()>window {recent.pop_first();}
    }
    let factor=1.+tolerance/10_000.;
    let peak=history.values().filter_map(|rows|{
        let size=rows.values().rev().find_map(|row|row.lines)?;
        rows.values().filter(|row|row.lines.is_some_and(|lines| {
            if size==0||lines==0{lines==size}else{lines.max(size) as f64<=factor*lines.min(size) as f64}
        })).map(|row|row.peak.div_ceil(1<<20)).max()
    }).max();
    if cancelled(){Err(HistoryError::Cancelled)}else{Ok(peak)}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_compiler_history() {
        let cases:Value=serde_json::from_str(include_str!("🧪️tests/history.json")).unwrap();
        for row in cases.as_array().unwrap(){
            let mut input=String::new();
            for record in row["fields"].as_array().unwrap(){
                input.push_str(&record.as_str().map_or_else(||record.to_string(),str::to_owned));
                input.push('\n');
            }
            if let Some(tail)=row.get("tail"){input.push_str(&tail.to_string());}
            let actual=peak_megabytes(input.as_bytes(),"crate_x|host|final",&||false);
            if row["name"]=="malformed valid completed row invalidates this ledger"{
                assert_eq!(actual,Err(HistoryError::Invalid));
            }else{
                assert_eq!(actual,Ok(row["peak"].as_u64()),"{}",row["name"]);
            }
            assert_eq!(peak_megabytes(input.as_bytes(),"crate_x|host|final",&||true),Err(HistoryError::Cancelled));
        }
    }
}
