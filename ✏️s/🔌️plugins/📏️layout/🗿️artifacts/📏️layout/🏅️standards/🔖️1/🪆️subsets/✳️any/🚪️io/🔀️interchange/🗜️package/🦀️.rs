//! 🗜️ The package the layout export writes: a ZIP whose `package-manifest.json` names the layout document it carries.
//!
//! @see https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
use super::*;
use semio_s_artifact_stdio_zip::standards::v2_0::subsets::base::io::{decode_zip, open_zip_directory, plan_zip_entry};

const MANIFEST: &str = "package-manifest.json";
const MANIFEST_SCHEMA: &str = "layout.package-manifest/v1";

#[derive(semio_framework_value_derive::FromValue)]
struct Manifest {
    schema: String,
    document: String,
}

/// 🧮️ Refuses an archive whose central directory declares more than an import reads, before anything is expanded.
fn admit_declared(bytes: &[u8]) -> Result<(), String> {
    let directory = open_zip_directory(bytes).map_err(|error| error.to_string())?;
    if directory.count > MAX_INTERCHANGE_ITEMS {
        return Err("layout.package.member-limit".into());
    }
    let (mut position, mut total) = (directory.offset, 0usize);
    for _ in 0..directory.count {
        let (plan, next) = plan_zip_entry(bytes, position).map_err(|error| error.to_string())?;
        total = total.checked_add(plan.uncompressed_size).filter(|total| *total <= MAX_INTERCHANGE_CONTENT_BYTES).ok_or("layout.interchange.byte-limit")?;
        position = next;
    }
    Ok(())
}

fn utf8(data: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(data).map_err(|error| error.to_string())
}

pub(super) fn import(bytes: &[u8], control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<LayoutSnapshot>, String> {
    admit_declared(bytes)?;
    let archive = decode_zip(bytes).map_err(|error| error.to_string())?;
    checkpoint(control, 0, archive.entries.len())?;
    let member = |name: &str| archive.entries.iter().find(|entry| entry.name == name).ok_or_else(|| format!("layout.package.missing-member:{name}"));
    let manifest: Manifest = semio_framework_pack_json::from_json_str(utf8(&member(MANIFEST)?.data[..])?, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.to_string())?;
    if manifest.schema != MANIFEST_SCHEMA {
        return Err("layout.package.manifest-schema".into());
    }
    let value = crate::import::deserializers::artifacts::json::v_rfc8259::any::deserialize_text(utf8(&member(&manifest.document)?.data[..])?).map_err(|error| error.to_string())?;
    Ok(InterchangeResult { value, fidelity: "native", diagnostics: Vec::new() })
}
