//! 🪪️ The raster asset resolution and the artifact kind.

use super::*;

/// 🌉️ Resolves only content owned by the exact child in this snapshot. A wire-decoded child that
/// has not yet been materialized by the host resolver fails soft without consulting shared state.
pub fn raster_asset(assets: &RasterOwnedMap<RasterAssetChild>, asset_id: &str) -> Option<RasterImageAsset> {
    let handle = assets.get(asset_id)?;
    let image = handle.local_owner::<SemioImageSnapshot>()?;
    crate::raster_asset_from_semio_image_snapshot(image.as_ref()).ok()
}

/// 🏷️ The `2d.raster` artifact kind — lifted out of `create_raster_app`'s `.artifact_kind(…)` call so
/// both the app manifest and (in the future) any other consumer can share one definition.
///
/// 🗄️ `export_stdio_kinds`/`import_stdio_kinds` are READ from `🚪️io`'s own two functions rather than
/// re-listed here (🗒️note's convention, `🗒️note/🗿️artifacts/🗒️note/🦀️.rs:101-102`). Before this the
/// two surfaces disagreed three ways — `🚪️io` listed all 9 formats, this spec listed 2, and
/// `io_registry::entries()` registered 9 — which matters because
/// `negotiate_wire_format` (`🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/🦀️.rs`) picks a workflow wire
/// straight out of THESE lists: anything listed here that has no real codec becomes an edge that
/// always fails at run time. The io functions now list only the hops that genuinely encode/decode;
/// the composer registry deliberately still carries all 9 so a refused hop answers with its own
/// typed reason instead of a bare "no route" (block's `📓️w3-io.md` §2 records the same rule).
/// `export_formats`/`import_formats` stay empty: they are the pre-stdio format-enum peer that
/// 🗒️note, 🧱️block and every stdio artifact also leave empty.
pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        id: "2d.raster".into(),
        label: semio_ui_locale::LocalizedLabel::native("2D Raster", "2D-Rasterbild"),
        source_format: "raster.document".into(),
        component_kind: "raster".into(),
        dimension: "2d".into(),
        media_capability: semio_plugin::OsMediaCapability::MeshOnly,
        media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::TwoD, form: semio_plugin::MediaForm::Raster },
        schema: RASTER_DOCUMENT_SCHEMA.into(),
        export_formats: vec![],
        import_formats: vec![],
        export_stdio_kinds: semio_s_artifact_raster_raster_model::snapshot::RASTER_EXPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect(),
        import_stdio_kinds: semio_s_artifact_raster_raster_model::snapshot::RASTER_IMPORT_STDIO_KINDS.iter().map(|kind| (*kind).to_owned()).collect(),
    }
}
