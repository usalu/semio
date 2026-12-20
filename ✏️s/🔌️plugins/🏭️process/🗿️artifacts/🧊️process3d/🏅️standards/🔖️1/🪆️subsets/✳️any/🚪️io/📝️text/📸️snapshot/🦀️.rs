//! 📜️ Process3d artifact — textual document grammar surface + laws (constitutional: dsl).

//#region 📖️SemioGrammar
/// 📖️ Normative handcrafted text grammar for this facet (`dialect grammar`).
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

use crate::snapshot::Process3dSnapshot;

/// 🗄️ The timber-beam-joinery example fixture, handcrafted in this artifact's DSL (`pack::snapshot::ArtifactDsl`).
pub const PROCESS_3D_TIMBER_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🎬️demo/🗣️.dsl.semio");

/// 🌲️ The concrete forest example fixture — the real hexagonal-cut concrete forest piece
/// (`crate::REFERENCE_SOLID_CONCRETE_FOREST_LEFT`) with every concrete-catalog machine applied once;
/// handcrafted in the artifact's canonical text grammar.
pub const PROCESS_3D_CONCRETE_FOREST_EXAMPLE_TEXT: &str = include_str!("../../../🖼️assets/🌲️concrete-forest/🗣️.dsl.semio");

/// 🗄️ The drilled-plate example fixture, handcrafted in the derived spec-driven text.
pub const PROCESS_3D_PLATE_EXAMPLE_TEXT: &str = r#"semio process.process3d.dsl v1
stock-id=plate stock-label=Plate workshop=machines=[ { id=saw icon-id=scissors label=en="Generic Saw" de="Allgemeine Säge" description=en="A saw that cuts a straight kerf through the stock." de="Eine Säge, die eine gerade Schnittfuge durch das Werkstück schneidet." capabilities=[ { id=cut icon-id=scissors label=en=Cut de=Schnitt description=en="Cuts a straight kerf of the given length and depth." de="Schneidet eine gerade Schnittfuge der angegebenen Länge und Tiefe." parameters=[ { id=kerf value=0.05 unit=length min=0.001 max=0.5 step=0.001 label=en=Kerf de=Schnittfuge } { id=length value=0.5 unit=length min=0.01 max=5 step=0.001 label=en=Length de="Länge" } { id=depth value=0.5 unit=length min=0.01 max=5 step=0.001 label=en=Depth de=Tiefe } ] rules=[ ] duration=setup-seconds=2 seconds-per-cubic-meter=120
blade-cut kerf=kerf length=length depth=depth } ] } { id=drill icon-id=circle-dot label=en="Generic Drill" de="Allgemeine Bohrmaschine" description=en="A drill that bores a round hole into the stock." de="Eine Bohrmaschine, die ein rundes Loch in das Werkstück bohrt." capabilities=[ { id=drill icon-id=circle-dot label=en=Drill de=Bohren description=en="Bores a round hole of the given radius and depth." de="Bohrt ein rundes Loch mit dem angegebenen Radius und der angegebenen Tiefe." parameters=[ { id=radius value=0.05 unit=length min=0.002 max=0.5 step=0.001 label=en=Radius de=Radius } { id=depth value=0.3 unit=length min=0.01 max=5 step=0.001 label=en=Depth de=Tiefe } ] rules=[ ] duration=setup-seconds=3 seconds-per-cubic-meter=300
bore-drill radius=radius depth=depth } ] } { id=attacher icon-id=plus label=en="Generic Attacher" de="Allgemeiner Anbauer" description=en="An attacher that adds a cylindrical component to the stock." de="Ein Anbauer, der dem Werkstück ein zylindrisches Bauteil hinzufügt." capabilities=[ { id=attach icon-id=plus label=en=Attach de="Anfügen" description=en="Attaches a cylinder of the given radius and length." de="Fügt einen Zylinder mit dem angegebenen Radius und der angegebenen Länge an." parameters=[ { id=radius value=0.03 unit=length min=0.002 max=0.5 step=0.001 label=en=Radius de=Radius } { id=length value=0.2 unit=length min=0.01 max=5 step=0.001 label=en=Length de="Länge" } ] rules=[ ] duration=setup-seconds=5 seconds-per-cubic-meter=200
cylinder-attach radius=radius length=length } ] } ] stock-pose=position=@0,0,0.01 axis=^0,0,1 angle=0rad stock-payload=id=plate label=Plate pose=position=@0,0,0.01 axis=^0,0,1 angle=0rad
box width=1.2m depth=0.8m height=0.02m stock-solid=child_id=stock-brep-6465c414ef410fd1 target=artifact-id=stock-brep-6465c414ef410fd1 artifact-kind=s.stdio.semio standard=v1 subset=brep steps=child_id=steps-flow-731de264afe63496 target=artifact-id=steps-flow-731de264afe63496 artifact-kind=s.stdio.semio standard=v1 subset=flow step-payloads=[ { id=drill-1 label="Drill Corner 1" input=plate enabled=true origin=machine-id=drill capability-id=drill
drill radius=0.008m depth=0.06m pose=position=@-0.45,-0.28,0.01 axis=^0,0,1 angle=0rad } { id=drill-2 label="Drill Corner 2" input="drill-1#0" enabled=true origin=machine-id=drill capability-id=drill
drill radius=0.008m depth=0.06m pose=position=@0.45,-0.28,0.01 axis=^0,0,1 angle=0rad } { id=drill-3 label="Drill Corner 3" input="drill-2#0" enabled=true origin=machine-id=drill capability-id=drill
drill radius=0.008m depth=0.06m pose=position=@-0.45,0.28,0.01 axis=^0,0,1 angle=0rad } { id=drill-4 label="Drill Corner 4" input="drill-3#0" enabled=true origin=machine-id=drill capability-id=drill
drill radius=0.008m depth=0.06m pose=position=@0.45,0.28,0.01 axis=^0,0,1 angle=0rad } ] tool-solids=[ ]
"#;

/// 📖️ Parses `.process3d` DSL text into a `Process3dSnapshot`.
pub fn parse_dsl(text: &str) -> Result<Process3dSnapshot, semio_framework_diagnostic::TextError> {
    <Process3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(text)
}

/// 🖨️ Prints a `Process3dSnapshot` back to `.process3d` DSL text.
pub fn print_dsl(document: &Process3dSnapshot) -> String {
    pack::snapshot::ArtifactDsl::print_dsl(document)
}

//#region 🧪️Tests
//#endregion 🧪️Tests

//#region 🚚️Carrier
/// 🚚️ The carrier this facet's `parse`/`print` speak, named as the schema names the export.
pub type Process3dSnapshotText = String;
//#endregion 🚚️Carrier

#[allow(unused_imports)]
mod snapshot_codec {
use super::*;
use crate::snapshot::*;
use crate::{snapshot::Capability, snapshot::CapabilityParameter, snapshot::CapabilityRule, snapshot::MeasureRecipe, snapshot::Pose, snapshot::ProcessStep, snapshot::Stock, snapshot::WorkingSolid, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::mounted_pack_rt as mounted;

/// ✉️ Text and pack are two encodings of the one derived `__dsl_spec()`.
impl pack::snapshot::ArtifactDsl for Process3dSnapshot {
    const EXTENSION: &'static str = "process3d";
    fn envelope_id() -> &'static str {
        "process.process3d"
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
}
#[cfg(test)] pub use snapshot_codec::*;

#[allow(unused_imports)]
mod snapshot_wire_codec {
use super::*;
use crate::snapshot::*;
use crate::{snapshot::Capability, snapshot::CapabilityParameter, snapshot::CapabilityRule, snapshot::MeasureRecipe, snapshot::Pose, snapshot::ProcessStep, snapshot::Stock, snapshot::WorkingSolid, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::mounted_pack_rt as mounted;

/// 🔁️ One JSON report of carrying `dsl_text` through this subset's own codecs, for a
/// language-neutral test adapter. `pack::snapshot::ArtifactDsl`/`pack::snapshot::ArtifactPack` and their error types
/// are unnameable outside this crate, so the identity law's evidence is produced here and handed
/// over as text.
///
/// `canonicalText` is `print_dsl` of the parsed document and `canonicalTextAgain` is `print_dsl` of
/// re-parsing that — [`pack::snapshot::ArtifactDsl`]'s own documented LAW is that canonical output is a
/// `parse_dsl` fixpoint, so the two must be byte-identical. `packDecoded` comes back through the
/// binary codec, so agreeing on one snapshot cannot be achieved by carrying text bytes across.
pub fn process3d_identity_report_json(dsl_text: &str) -> Result<String, String> {
    let parsed = <Process3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(dsl_text).map_err(|error| error.to_string())?;
    let canonical = <Process3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&parsed);
    let reparsed = <Process3dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(&canonical).map_err(|error| error.to_string())?;
    let canonical_again = <Process3dSnapshot as pack::snapshot::ArtifactDsl>::print_dsl(&reparsed);
    let packed = <Process3dSnapshot as pack::snapshot::ArtifactPack>::encode_pack(&reparsed);
    let unpacked = <Process3dSnapshot as pack::snapshot::ArtifactPack>::decode_pack(&packed).map_err(|error| error.to_string())?;
    let report = semio_framework_pack_json::object([
        ("parsed".to_string(), semio_framework_pack_json::from_dsl_value(&ToValue::to_value(&parsed))),
        ("reparsed".to_string(), semio_framework_pack_json::from_dsl_value(&ToValue::to_value(&reparsed))),
        ("packDecoded".to_string(), semio_framework_pack_json::from_dsl_value(&ToValue::to_value(&unpacked))),
        ("canonicalText".to_string(), semio_framework_pack_json::Value::String(canonical)),
        ("canonicalTextAgain".to_string(), semio_framework_pack_json::Value::String(canonical_again)),
    ]);
    Ok(semio_framework_pack_json::to_string(&report))
}
}
pub use snapshot_wire_codec::*;

#[allow(unused_imports)]
mod snapshot_wire2_codec {
use super::*;
use crate::snapshot::*;
use crate::{snapshot::Capability, snapshot::CapabilityParameter, snapshot::CapabilityRule, snapshot::MeasureRecipe, snapshot::Pose, snapshot::ProcessStep, snapshot::Stock, snapshot::WorkingSolid, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value::FromValue;
use semio_framework_value::ToValue;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::mounted_pack_rt as mounted;


}
#[cfg(test)] pub use snapshot_wire2_codec::*;

#[allow(unused_imports)]
mod snapshot_wire3_codec {
use crate::*;
use crate::{snapshot::Capability, snapshot::CapabilityParameter, snapshot::CapabilityRule, snapshot::MachineCatalog, snapshot::MeasureRecipe, snapshot::Pose, snapshot::ProcessStep, snapshot::Stock, snapshot::StockQuantity, snapshot::Workshop, snapshot::WorkshopMachine};
use framework_schema::ArtifactSchema;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use pack::snapshot::ArtifactDsl;
use crate::{standards::v1::subsets::any::io::component::text::snapshot::PROCESS_3D_CONCRETE_FOREST_EXAMPLE_TEXT as CONCRETE_FOREST_EXAMPLE_DSL, standards::v1::subsets::any::io::component::text::snapshot::PROCESS_3D_PLATE_EXAMPLE_TEXT as PLATE_EXAMPLE_DSL, standards::v1::subsets::any::io::component::text::snapshot::PROCESS_3D_TIMBER_EXAMPLE_TEXT as TIMBER_EXAMPLE_DSL};

pub fn default_document() -> crate::snapshot::Process3dSnapshot {
    crate::snapshot::Process3dSnapshot::parse_dsl(TIMBER_EXAMPLE_DSL).unwrap_or_default()
}

pub fn plate_document() -> crate::snapshot::Process3dSnapshot {
    crate::snapshot::Process3dSnapshot::parse_dsl(PLATE_EXAMPLE_DSL).unwrap_or_else(|_| default_document())
}

/// 🌲️ The concrete forest example: the reused hexagonal-cut concrete forest piece processed by every
/// machine of the concrete catalog.
pub fn concrete_forest_document() -> crate::snapshot::Process3dSnapshot {
    crate::snapshot::Process3dSnapshot::parse_dsl(CONCRETE_FOREST_EXAMPLE_DSL).unwrap_or_else(|_| default_document())
}
}
pub use snapshot_wire3_codec::*;
