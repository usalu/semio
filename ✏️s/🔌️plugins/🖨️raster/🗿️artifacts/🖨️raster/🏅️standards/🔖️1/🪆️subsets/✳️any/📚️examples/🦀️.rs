//! 📚️ Raster examples: the example documents the subset advertises.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use schema::ArtifactSchema;
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
/// 📄️ The demo document every raster surface lands on right after boot (the shell replays `setActiveExample demo`): the
/// committed `📚️examples/🎬️demo` Semio-logo carrier, read through the artifact's own text codec so the `.dsl.semio` asset
/// stays the single source of truth instead of being restated in Rust.
pub fn default_raster_document() -> Result<RasterSnapshot, semio_framework_diagnostic::TextError> {
    semio_s_artifact_raster_raster_model::io::text::snapshot::parse_dsl(art_raster_demo::PRIMARY_TEXT)
}

/// 📚️ The committed carrier of a registered example, read through the text codec; `None` for an id nothing registers.
pub fn raster_example_document(example_id: &str) -> Option<Result<RasterSnapshot, semio_framework_diagnostic::TextError>> {
    let text = match example_id {
        art_raster_demo::ID => return Some(default_raster_document()),
        art_raster_sunset::ID => art_raster_sunset::PRIMARY_TEXT,
        art_raster_emblem_study::ID => art_raster_emblem_study::PRIMARY_TEXT,
        _ => return None,
    };
    Some(semio_s_artifact_raster_raster_model::io::text::snapshot::parse_dsl(text))
}

/// 🚨️ Reads every registered carrier and names the first one the codec refuses; app assembly and a law demand `Ok`.
pub fn check_carriers() -> Result<(), String> {
    for id in [art_raster_demo::ID, art_raster_sunset::ID, art_raster_emblem_study::ID] {
        match raster_example_document(id) {
            Some(Ok(document)) => semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document),
            Some(Err(error)) => return Err(format!("raster example carrier `{id}` does not parse: {error:?}")),
            None => return Err(format!("raster example `{id}` is not registered")),
        }
    }
    Ok(())
}

//#region 🪢️TaxonomyMounts
#[path = "🎬️demo/🦀️.rs"]
pub mod art_raster_demo;
#[path = "🖼️emblem-study/🦀️.rs"]
pub mod art_raster_emblem_study;
#[path = "🌅️sunset/🦀️.rs"]
pub mod art_raster_sunset;
//#endregion 🪢️TaxonomyMounts
