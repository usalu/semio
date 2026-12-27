//! 🌉️ One format-neutral view of a block kind (node, object or part) and its projections to and from the
//! `s.stdio.semio@v1` hubs. The artifacts' `🚪️io` leaves adapt their snapshot to [`BlockView`] and back.
//!
//! Coordinates are the block's own, copied verbatim: the 2D board plane is x right and y down like the
//! drawing hub (handle = kind centre + radius·(cos angle, sin angle), angle in radians); the 3D world is
//! Z-up, the same numbers the world renderer places representation meshes and vortices with.

#![allow(async_fn_in_trait)]

#[cfg(feature = "brep")]
#[path = "🧊️brep/🦀️.rs"]
pub mod brep;
#[path = "🖊️drawing/🦀️.rs"]
pub mod drawing;
#[cfg(feature = "mesh")]
#[path = "🔺️mesh/🦀️.rs"]
pub mod mesh;
#[path = "📊️rows/🦀️.rs"]
pub mod rows;

use semio_framework::io_schema::{IoError, IoPayload};
use semio_framework_diagnostic::{Diagnostic, FaultCode, FaultScope, Severity, TextSpan};
use semio_s_plugin_block::{BlockAttribute, BlockAuthor, BlockCompatibilityRule, BlockKindIdentity, BlockRepresentation};

pub use semio_framework_pack as pack;

//#region 🔖️Dialects
macro_rules! hub_dialect {
    ($name:ident, $subset:literal) => {
        /// 🎯️ One `s.stdio.semio@v1` hub coordinate.
        pub const $name: semio_framework_artifact_reference::Dialect = semio_framework_artifact_reference::Dialect { artifact_kind: "s.stdio.semio", standard: semio_framework_artifact_reference::StandardId("v1"), subset: semio_framework_artifact_reference::SubsetId($subset) };
    };
}
hub_dialect!(DRAWING_DIALECT, "drawing");
hub_dialect!(MESH_DIALECT, "mesh");
hub_dialect!(TABLE_DIALECT, "table");
hub_dialect!(GRAPH_DIALECT, "graph");
hub_dialect!(KIT_DIALECT, "kit");
//#endregion 🔖️Dialects

//#region 🔖️View
/// 🔘️ One handle, vortex or grip kind.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PortKind {
    pub id: String,
    pub name: String,
    pub label: String,
    pub color: String,
    pub link_kind: String,
}

/// 🔩️ One handle, vortex or grip; a projection that has no planar or spatial placement leaves it empty.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Port {
    pub id: String,
    pub kind: String,
    pub label: Option<String>,
    pub planar: Option<Planar>,
    pub spatial: Option<Spatial>,
}

/// 📐️ Rim placement in the board plane.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Planar {
    pub angle: f64,
    pub distance: f64,
}

/// 🧭️ Placement in the block's Z-up world.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spatial {
    pub position: [f64; 3],
    pub direction: [f64; 3],
    pub radius: f64,
}

/// ⭕️ The kind's flat presentation.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outline {
    pub shape: Option<String>,
    pub radius: Option<f64>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub color: Option<String>,
    pub icon_kind: Option<String>,
}

/// 🧱️ The content of one block document, whichever dimension it has.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlockView {
    pub identity: BlockKindIdentity,
    pub outline: Outline,
    pub port_kinds: Vec<PortKind>,
    pub ports: Vec<Port>,
    pub compatibility: Vec<BlockCompatibilityRule>,
    pub attributes: Vec<BlockAttribute>,
    pub authors: Vec<BlockAuthor>,
    pub representations: Vec<BlockRepresentation>,
}

/// 🏷️ The words one dimension uses for its kind and its ports.
#[derive(Clone, Copy, Debug)]
pub struct Vocabulary {
    pub kind: &'static str,
    pub port: &'static str,
    pub port_kind: &'static str,
}

/// 🔵️ `NodeKind` words.
pub const NODE: Vocabulary = Vocabulary { kind: "node-kind", port: "handle", port_kind: "handle-kind" };
/// 🧊️ `ObjectKind` words.
pub const OBJECT: Vocabulary = Vocabulary { kind: "object-kind", port: "vortex", port_kind: "vortex-kind" };
/// 🖐️ `PartKind` words.
pub const PART: Vocabulary = Vocabulary { kind: "part-kind", port: "grip", port_kind: "grip-kind" };
//#endregion 🔖️View

//#region 🔖️Results
/// ⚠️ One kind of content a hop could not carry.
pub fn loss(code: &'static str, message: impl Into<String>) -> Diagnostic {
    Diagnostic { code: FaultCode::new(code), severity: Severity::Warning, span: TextSpan::at(1, 1), message: message.into(), expected: None, scope: FaultScope::default() }
}

/// ❌️ A typed refusal.
pub fn refusal(message: impl Into<String>) -> IoError {
    IoError::from_value_error(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message.into()))
}

/// 📦️ The binary pack a hub or block dialect carries.
pub fn decode<S: semio_framework_pack::snapshot::ArtifactPack>(payload: &IoPayload) -> Result<S, IoError> {
    let IoPayload::Binary(bytes) = payload else { return Err(refusal("block hub import: expected a binary snapshot pack")) };
    S::decode_pack(bytes).map_err(|error| refusal(format!("block hub import: {error:?}")))
}

impl BlockView {
    /// 🕳️ One diagnostic per non-empty content class a target has no place for.
    pub fn dropped(&self, target: &str, classes: &[Class]) -> Vec<Diagnostic> {
        classes
            .iter()
            .filter(|class| match class {
                Class::Identity => self.identity.variant.is_some() || !self.identity.description.is_empty() || self.identity.icon.is_some() || self.identity.unit.is_some(),
                Class::Outline => self.outline != Outline::default(),
                Class::PortKindStyle => self.port_kinds.iter().any(|kind| !kind.label.is_empty() || !kind.color.is_empty() || !kind.link_kind.is_empty()),
                Class::Ports => !self.ports.is_empty(),
                Class::PortKinds => !self.port_kinds.is_empty(),
                Class::Compatibility => !self.compatibility.is_empty(),
                Class::Attributes => !self.attributes.is_empty(),
                Class::Authors => !self.authors.is_empty(),
                Class::Representations => !self.representations.is_empty(),
            })
            .map(|class| loss("io.block.dropped", format!("{target} has no place for the block's {}", class.words())))
            .collect()
    }
}

/// 🗂️ A content class of a block kind.
#[derive(Clone, Copy, Debug)]
pub enum Class {
    Identity,
    Outline,
    PortKinds,
    PortKindStyle,
    Ports,
    Compatibility,
    Attributes,
    Authors,
    Representations,
}

impl Class {
    /// 🔤️ The class named for a diagnostic.
    const fn words(self) -> &'static str {
        match self {
            Self::Identity => "variant, description, icon and unit",
            Self::Outline => "presentation",
            Self::PortKinds => "port kinds",
            Self::PortKindStyle => "port kind label, color and default link kind",
            Self::Ports => "ports",
            Self::Compatibility => "compatibility rules",
            Self::Attributes => "attributes",
            Self::Authors => "authors",
            Self::Representations => "representations",
        }
    }
}
//#endregion 🔖️Results

//#region 🔖️Hops
/// 📤️ One lossy `Serializer` leaf from a block snapshot to a hub pack; the body yields the hub snapshot and its losses.
#[macro_export]
macro_rules! export_hop {
    ($name:ident, $snapshot:ty, $into:expr, |$from:ident| $body:expr) => {
        /// 📤️ Block to hub.
        pub struct $name;

        impl ::semio_os_kernel::io::io_mechanism::Serializer<$snapshot> for $name {
            const INTO: ::semio_framework_artifact_reference::Dialect = $into;
            const FIDELITY: ::semio_framework::io_schema::IoFidelity = ::semio_framework::io_schema::IoFidelity::Lossy;
            async fn serialize($from: &$snapshot, _: &::semio_os_kernel::io::io_mechanism::ArchiveChildren, control: &mut ::semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> ::semio_framework::io_schema::IoResult<::semio_framework::io_schema::IoPayload> {
                control.checkpoint().map_err(::semio_framework::io_schema::IoError::from_value_error)?;
                let outcome: ::semio_framework::io_schema::IoOutcome<_> = $body;
                Ok(::semio_framework::io_schema::IoOutcome { value: ::semio_framework::io_schema::IoPayload::Binary($crate::pack::snapshot::ArtifactPack::encode_pack(&outcome.value)), diagnostics: outcome.diagnostics })
            }
        }
    };
}

/// 📥️ One lossy `Deserializer` leaf from a hub pack to a block snapshot; the body yields the block snapshot and its losses.
#[macro_export]
macro_rules! import_hop {
    ($name:ident, $snapshot:ty, $from:expr, |$hub:ident: $hub_type:ty| $body:expr) => {
        /// 📥️ Hub to block.
        pub struct $name;

        impl ::semio_os_kernel::io::io_mechanism::Deserializer<$snapshot> for $name {
            const FROM: ::semio_framework_artifact_reference::Dialect = $from;
            const FIDELITY: ::semio_framework::io_schema::IoFidelity = ::semio_framework::io_schema::IoFidelity::Lossy;
            async fn deserialize(payload: &::semio_framework::io_schema::IoPayload, control: &mut ::semio_os_kernel::io::io_mechanism::IoRunControl<'_, '_>) -> ::semio_framework::io_schema::IoResult<$snapshot> {
                control.checkpoint().map_err(::semio_framework::io_schema::IoError::from_value_error)?;
                let $hub: $hub_type = $crate::decode(payload)?;
                $body
            }
        }
    };
}
//#endregion 🔖️Hops
