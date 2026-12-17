//! 🧪️ Decode the exact WFC bitmap snapshot represented by one bounded MCP pack and SPR pair.
use std::io::{self, Read};
use semio_s_artifact_wfc_bitmap_inferences::BitmapMutation;
use semio_s_artifact_wfc_bitmap_snapshot::BitmapSnapshot;

const MAX_PAIR_BYTES: usize = 8 * 1024 * 1024;
const MAX_INPUT_BYTES: usize = 2 * ((MAX_PAIR_BYTES + 2) / 3 * 4) + 4096;

fn check_identity(schema: &str, dialect: Option<&(String, String, String)>) -> Result<(), String> {
    if schema != "s.wfc.bitmap" { return Err("SPR schema is not s.wfc.bitmap".into()); }
    let expected = ("s.wfc.bitmap".to_string(), "1".to_string(), "*".to_string());
    if dialect != Some(&expected) { return Err("SPR dialect is not s.wfc.bitmap@1/*".into()); }
    Ok(())
}

fn decode() -> Result<String, String> {
    let mut input = Vec::new();
    io::stdin().lock().take((MAX_INPUT_BYTES + 1) as u64).read_to_end(&mut input).map_err(|error| error.to_string())?;
    if input.len() > MAX_INPUT_BYTES { return Err("snapshot input exceeds its byte limit".into()); }
    let value: serde_json::Value = serde_json::from_slice(&input).map_err(|error| error.to_string())?;
    let content = value.as_object().ok_or("snapshot content must be an object")?;
    let field = |key| content.get(key).and_then(serde_json::Value::as_str).ok_or_else(|| format!("missing {key}"));
    let pack = base64_codec::base64_standard_decode(field("packBase64")?).map_err(|error| error.to_string())?;
    let spr = base64_codec::base64_standard_decode(field("sprBase64")?).map_err(|error| error.to_string())?;
    if pack.is_empty() || spr.is_empty() || pack.len() > MAX_PAIR_BYTES || spr.len() > MAX_PAIR_BYTES { return Err("pack or SPR is empty or exceeds its byte limit".into()); }
    let history = semio_framework_async::poll::resolve_ready(semio_os_spr::decode_history(&spr, &semio_os_spr::DecodeOptions::default())).map_err(|error| error.to_string())?;
    check_identity(&history.schema, history.composition.as_ref().and_then(|value| value.dialect.as_ref()))?;
    let snapshot = semio_framework_async::poll::resolve_ready(semio_plugin_decl_surface::artifact_pair_snapshot::<BitmapSnapshot, BitmapMutation>(&pack, &spr)).map_err(|error| error.to_string())?;
    if snapshot.schema != "s.wfc.bitmap" { return Err("snapshot schema is not s.wfc.bitmap".into()); }
    Ok(semio_framework_pack_json::to_json_string(&snapshot))
}

fn main() {
    match decode() {
        Ok(snapshot) => println!("{snapshot}"),
        Err(error) => { eprintln!("WFC snapshot refused: {error}"); std::process::exit(1); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_cases() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("identity-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let dialect = row["dialect"].as_array().map(|parts| (parts[0].as_str().unwrap().into(), parts[1].as_str().unwrap().into(), parts[2].as_str().unwrap().into()));
            assert_eq!(check_identity(row["schema"].as_str().unwrap(), dialect.as_ref()).is_ok(), row["accepted"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
