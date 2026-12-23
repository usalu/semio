//! 📜️ Raster artifact — textual document grammar surface + laws (constitutional: dsl).

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::snapshot::RasterSnapshot;

/// 📄️ The `semio` example document, handcrafted in the `.raster` DSL.
pub const SEMIO_RASTER_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🎬️demo/🗣️.dsl.semio");

/// 📖️ Parses `.raster` DSL text into a `RasterSnapshot`.
pub fn parse_dsl(text: &str) -> Result<RasterSnapshot, semio_framework_diagnostic::TextError> {
    <RasterSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a `RasterSnapshot` back to `.raster` DSL text.
pub fn print_dsl(document: &RasterSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

//#region 🧪️Tests
//#endregion 🧪️Tests

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type RasterSnapshotText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::snapshot::*;
use crate::{RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};
use schema::ArtifactSchema;
use super::record::RasterNativeDocument;

/// 🖨️ Prints the owner's literal typed forest and intrinsic records.
pub fn print_pack_record_text(snapshot:&RasterSnapshot)->String{
 semio_framework_dsl_record::print(&RasterNativeDocument::ordinary(snapshot).__dsl_to_record(),&RasterNativeDocument::__dsl_spec(),semio_framework_dsl_record::JoinMode::Document)
}

/// 📖️ Reconstructs the literal native forest without an embedded layer or child container.
pub fn parse_pack_record_text(body:&str)->Result<RasterSnapshot,semio_framework_diagnostic::TextError>{
 let record=semio_framework_dsl_record::parse(body,&RasterNativeDocument::__dsl_spec(),&semio_framework_dsl_record::ParseOptions{limits:semio_framework_diagnostic::Limits::default(),mode:semio_framework_dsl_record::SourceMode::Document})?;
 RasterNativeDocument::__dsl_from_record(&record)?.ordinary_snapshot().map_err(|error|semio_framework_diagnostic::TextError::from_value_error(error,semio_framework_diagnostic::TextSpan::at(1,1)))
}

/// ✉️ Native text and pack encode the same literal typed Raster graph.
impl pack::snapshot::ArtifactDsl for RasterSnapshot {
    const EXTENSION: &'static str = "raster";
    fn envelope_id() -> &'static str {
        "raster.raster"
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        parse_pack_record_text(body)
    }
    fn print_dsl(&self) -> String {
        let body = print_pack_record_text(self);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
}
#[cfg(test)] pub use snapshot_codec::*;

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::snapshot::RasterSnapshot;


struct RetainedSnapshot(Option<RasterSnapshot>);

impl Drop for RetainedSnapshot {
    fn drop(&mut self) {
        if let Some(snapshot) = self.0.take() {
            if let Err(error) = crate::retire_raster_value_cold(snapshot) {
                if !std::thread::panicking() { panic!("raster DSL snapshot retirement failed: {error:?}"); }
            }
        }
    }
}

/// 🔁️ Parses the committed `.dsl.semio` example, prints it back and parses that, answering
/// `{"printed": …, "snapshot": …, "reparsed": …}` so a caller can weigh the identity law's two
/// halves — the bytes against the committed artifact, and the projection against itself.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn round_trip_raster_dsl(text: &str) -> Result<String, String> {
    round_trip_with(text, <RasterSnapshot as pack::snapshot::ArtifactDsl>::print_dsl)
}

pub(super) fn round_trip_with(text: &str, print: impl FnOnce(&RasterSnapshot) -> String) -> Result<String, String> {
    use pack::snapshot::ArtifactDsl;
    let parsed = RetainedSnapshot(Some(<RasterSnapshot as ArtifactDsl>::parse_dsl(text).map_err(|error| format!("the committed raster example does not parse: {error:?}"))?));
    let printed = print(parsed.0.as_ref().expect("parsed raster remains owned"));
    let reparsed = RetainedSnapshot(Some(<RasterSnapshot as ArtifactDsl>::parse_dsl(&printed).map_err(|error| format!("the reprinted raster document does not parse: {error:?}"))?));
    let value = semio_framework_pack_json::object([
        ("printed".to_string(), semio_framework_pack_json::Value::from(printed)),
        ("snapshot".to_string(), semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(parsed.0.as_ref().expect("parsed raster remains owned")))),
        ("reparsed".to_string(), semio_framework_pack_json::from_dsl_value(&semio_framework_value::ToValue::to_value(reparsed.0.as_ref().expect("reparsed raster remains owned")))),
    ]);
    Ok(semio_framework_pack_json::to_string(&value))
}
}
pub use mutations_codec::*;

#[cfg(test)]
mod round_trip_tests {
    use super::*;

    #[test]
    fn populated_document_round_trip_and_reparse_refusal_retire_snapshots() {
        let output = round_trip_raster_dsl(SEMIO_RASTER_EXAMPLE_TEXT).unwrap();
        let value: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(value["snapshot"], value["reparsed"]);
        assert_eq!(value["printed"].as_str(), Some(SEMIO_RASTER_EXAMPLE_TEXT));
        assert!(mutations_codec::round_trip_with(SEMIO_RASTER_EXAMPLE_TEXT, |_| "invalid".to_owned()).is_err());
        assert!(round_trip_raster_dsl("invalid").is_err());
        assert!(std::panic::catch_unwind(|| mutations_codec::round_trip_with(SEMIO_RASTER_EXAMPLE_TEXT, |_| panic!("printer failed"))).is_err());
    }
}


#[allow(unused_imports)]
pub mod snapshot_wire_codec {
use crate::*;
use crate::{RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};
use schema::ArtifactSchema;
/// 🌱️ Relocated verbatim from `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES,
/// rule 3: pure helpers over document types live in `🧬️schema/`). Every external call site now reads
/// `crate::standards::v1::subsets::any::schema::…` (the artifact root's own pre-existing `pub mod schema { pub
/// use crate::standards::v1::subsets::any::schema::standards::v1::subsets::any::schema::*; }` shim keeps that path resolving).
use crate::snapshot::RasterSnapshot;

/// 🔁️ Entities this module's schema exports and its crate declares elsewhere.


pub fn empty_raster_snapshot() -> RasterSnapshot {
    RasterSnapshot { schema: RASTER_DOCUMENT_SCHEMA.into(), id: "raster".into(), title: Some("Untitled".into()), canvas: Default::default(), guides: Vec::new(), layers: Vec::new(), assets: RasterOwnedMap::new() }
}

/// 🖼️ `pub` (not `fn` as it was inside `⚙️engine`, where crate-locality made privacy moot): now called
/// cross-module from `🚪️io/🦀️.rs`'s `MediaImport` region (`raster_document_from_dwg_drawing`,
/// `raster_image_layer_and_asset`), which need a specific name/width/height rather than
/// `create_layer_of_kind`'s generic defaults.


/// 🫙️ The empty example document. Its one layer has a fixed identity, so every resolution of the empty example is the same
/// document and picking it again rewrites nothing.
pub fn empty_raster_document() -> RasterSnapshot {
    let mut document = empty_raster_snapshot();
    document.id = "empty".into();
    let mut background = create_pixel_layer("Background", 512, 512);
    if let RasterLayerNode::Pixel { id, .. } = &mut background {
        *id = "background".into();
    }
    document.layers = vec![background];
    document
}

}
pub use snapshot_wire_codec::*;


#[path="📦️record/🦀️.rs"]
pub mod record;
