//! 👥️ Layout presence: what a collaborator sees of this person beyond the framework's selection, pointer and camera —
//! the page in view and the outline of a running drag — and what each peer's presence paints on the shown page.
//! Ephemeral shared state: it is never part of the document.

use pack::snapshot::ArtifactPack;
use protocol::Mutation;
use semio_os_kernel::os_pack as pack;
use semio_plugin::app::InteractionView;
use semio_s_artifact_layout_layout_model::Page;
use serde_json::{json, Value};
use std::cell::RefCell;

/// 📏️ The most dragged frames one presence outlines; five numbers each keep the pack within the presence wire's limit.
pub const LAYOUT_PRESENCE_GHOSTS: usize = 24;
/// ⏱️ The least time between two published steps of one running drag.
pub const LAYOUT_PRESENCE_INTERVAL_MS: u64 = 100;
/// 👥️ The most peers one page paints, and the most selected frames of each.
const PEERS: usize = 16;
const PEER_SELECTION: usize = 32;

//#region 🔖️Presence
/// 👥️ The shared live state of one person in a Layout document.
#[derive(semio_framework_value::RetireOwned, semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_os_kernel::DslArtifact, semio_framework_value_derive::NativeReceive)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "layout.presence")]
#[dsl(layout = "lines")]
pub struct LayoutPresence {
    pub page_id: String,
    /// 👻️ The frames in flight as `[x, y, width, height, rotation]` each, in page units; empty at rest.
    pub ghosts: Vec<f64>,
}

/// 🔺️ Sparse delta of the shared state.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct LayoutPresenceDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub page_id: Option<String>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub ghosts: Option<Vec<f64>>,
}

impl protocol::MutationDiff<LayoutPresence> for LayoutPresenceDiff {}

impl protocol::ColdMutationDiff<LayoutPresence> for LayoutPresenceDiff {
    fn absorb(&mut self, other: Self) {
        if other.page_id.is_some() {
            self.page_id = other.page_id;
        }
        if other.ghosts.is_some() {
            self.ghosts = other.ghosts;
        }
    }

    fn apply(&self, unpublished: &mut LayoutPresence, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        *unpublished = LayoutPresence { page_id: self.page_id.clone().unwrap_or_else(|| unpublished.page_id.clone()), ghosts: self.ghosts.clone().unwrap_or_else(|| unpublished.ghosts.clone()) };
        Ok(())
    }
}

impl protocol::DiffAlgebra<LayoutPresence> for LayoutPresenceDiff {
    fn is_empty(&self) -> bool {
        self.page_id.is_none() && self.ghosts.is_none()
    }
}

impl protocol::ColdDiffAlgebra<LayoutPresence> for LayoutPresenceDiff {
    fn inverse(&self, base: &LayoutPresence) -> Self {
        Self { page_id: self.page_id.as_ref().map(|_| base.page_id.clone()), ghosts: self.ghosts.as_ref().map(|_| base.ghosts.clone()) }
    }
}

impl store::ArtifactPresenceSnapshot for LayoutPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}

impl pack::snapshot::ArtifactDsl for LayoutPresence {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl ArtifactPack for LayoutPresence {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for LayoutPresence {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️Presence

//#region 🔖️PresenceMutation
#[derive(Clone, Debug, PartialEq, semio_framework_value::RetireOwned, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_dsl_record_derive::DslOwnedReceiving)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum LayoutPresenceMutation {
    #[dsl(key = "share")]
    Share { page_id: String, ghosts: Vec<f64> },
}

impl Mutation<LayoutPresence> for LayoutPresenceMutation {
    type Diff = LayoutPresenceDiff;

    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence",
        semantic_kind: "share-presence",
        display_name: "Share Presence",
        emoji: "👥️",
        aggregate_variant: "Share",
        payload_schema: "🧬️schema/🔣️.json",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        &Self::DESCRIPTORS[0]
    }
}

impl protocol::ColdMutation<LayoutPresence> for LayoutPresenceMutation {
    type ReferenceDiff = LayoutPresenceDiff;
    fn diff(&self, base: &LayoutPresence) -> protocol::MutationOutcome<LayoutPresenceDiff> {
        let Self::Share { page_id, ghosts } = self;
        protocol::MutationOutcome::new(LayoutPresenceDiff { page_id: (&base.page_id != page_id).then(|| page_id.clone()), ghosts: (&base.ghosts != ghosts).then(|| ghosts.clone()) })
    }
    fn inverse(&self, base: &LayoutPresence) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::Share { page_id: base.page_id.clone(), ghosts: base.ghosts.clone() }])
    }
}

impl protocol::OpText for LayoutPresenceMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let body = if line.len() > keyword.len() { line[keyword.len()..].trim_start() } else { "" };
                let record = semio_framework_dsl_record::parse(body, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,(format!("unknown operation line '{line}'")).to_string(),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        let body = semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline);
        if body.is_empty() {
            keyword
        } else {
            format!("{keyword} {body}")
        }
    }
}

impl protocol::OpBinary for LayoutPresenceMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
dsl::original_ordinal_operation_receiving!(LayoutPresenceMutation);
//#endregion 🔖️PresenceMutation

//#region 🔖️Share
thread_local! {
    static SHARED: RefCell<Vec<(u32, LayoutPresence, u64)>> = const { RefCell::new(Vec::new()) };
}

/// 📡️ The mutation instance `instance` owes its peers for `next`: none while nothing changed, at most one per
/// [`LAYOUT_PRESENCE_INTERVAL_MS`] while a drag runs on one page, and always the one that ends a drag or turns the page.
pub fn share(instance: u32, next: LayoutPresence, now_ms: u64) -> Option<LayoutPresenceMutation> {
    SHARED.with_borrow_mut(|shared| {
        let at = shared.iter().position(|(other, ..)| *other == instance);
        if let Some((_, previous, sent)) = at.map(|at| &shared[at]) {
            let running = !next.ghosts.is_empty() && !previous.ghosts.is_empty() && next.page_id == previous.page_id;
            if *previous == next || (running && now_ms != 0 && now_ms.saturating_sub(*sent) < LAYOUT_PRESENCE_INTERVAL_MS) {
                return None;
            }
        }
        if let Some(at) = at {
            shared.remove(at);
        } else if shared.len() == PEERS {
            shared.remove(0);
        }
        shared.push((instance, next.clone(), now_ms));
        Some(LayoutPresenceMutation::Share { page_id: next.page_id, ghosts: next.ghosts })
    })
}
//#endregion 🔖️Share

//#region 🔖️Peers
/// 👤️ One other author as a page paints them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayoutPeer {
    pub color: u8,
    pub name: Option<String>,
    pub selected: Vec<String>,
    pub presence: Option<LayoutPresence>,
}

thread_local! {
    static DECODED: RefCell<Vec<(Vec<u8>, Option<LayoutPresence>)>> = const { RefCell::new(Vec::new()) };
}

fn parse(pack: &[u8]) -> Option<LayoutPresence> {
    if pack.len() > semio_os_kernel::PRESENCE_PEER_WIRE_LIMITS_V1.maximum_presence_pack_bytes {
        return None;
    }
    let presence: LayoutPresence = semio_framework_pack_json::from_json_str(std::str::from_utf8(pack).ok()?, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()?;
    let sane = !presence.page_id.is_empty() && presence.ghosts.len() % 5 == 0 && presence.ghosts.len() <= LAYOUT_PRESENCE_GHOSTS * 5 && presence.ghosts.iter().all(|value| value.is_finite());
    sane.then_some(presence)
}

/// 🔓️ The presence a peer's pack holds, decoded once per distinct bytes; anything malformed, oversized or foreign is no presence.
pub fn decode(pack: &[u8]) -> Option<LayoutPresence> {
    DECODED.with_borrow_mut(|decoded| {
        if let Some((_, presence)) = decoded.iter().find(|(bytes, _)| bytes == pack) {
            return presence.clone();
        }
        let presence = parse(pack);
        if decoded.len() == PEERS {
            decoded.remove(0);
        }
        decoded.push((pack.to_vec(), presence.clone()));
        presence
    })
}

/// 👥️ The other authors of the roster, in its order; a departed author is not in it.
pub fn peers(interaction: &InteractionView<'_>, domain: &str) -> Vec<LayoutPeer> {
    interaction.peers.iter().take(PEERS).map(|(_, peer)| LayoutPeer {
        color: peer.color.unwrap_or(0),
        name: peer.label.clone().filter(|label| !label.trim().is_empty()),
        selected: peer.interaction.iter().flat_map(|interaction| &interaction.domains).filter(|held| held.domain == domain).flat_map(|held| &held.selected).take(PEER_SELECTION).cloned().collect(),
        presence: peer.presence_pack.as_deref().and_then(decode),
    }).collect()
}
//#endregion 🔖️Peers

//#region 🔖️Paint
/// 🗣️ The name of an author who has none.
pub fn guest(locale: semio_plugin::Locale, number: usize) -> String {
    format!("{} {number}", if matches!(locale, semio_plugin::Locale::De) { "Gast" } else { "Guest" })
}

fn color(index: u8) -> [f64; 4] {
    const HUES: [f64; 12] = [0.0, 210.0, 120.0, 30.0, 270.0, 180.0, 330.0, 60.0, 240.0, 150.0, 300.0, 90.0];
    let hue = HUES[usize::from(index) % HUES.len()] / 30.0;
    let channel = |offset: f64| {
        let k = (offset + hue) % 12.0;
        0.45 - 0.68 * 0.45 * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
    };
    [channel(0.0), channel(8.0), channel(4.0), 1.0]
}

fn outline(id: String, [x, y, width, height, rotation]: [f64; 5], color: [f64; 4]) -> Value {
    let (sin, cos) = rotation.sin_cos();
    let (cx, cy) = (x + width * 0.5, y + height * 0.5);
    let corner = |dx: f64, dy: f64| [cx + dx * width * 0.5 * cos - dy * height * 0.5 * sin, cy + dx * width * 0.5 * sin + dy * height * 0.5 * cos];
    json!({ "id": id, "segments": [{ "kind": "move", "to": corner(-1.0, -1.0) }, { "kind": "line", "to": corner(1.0, -1.0) }, { "kind": "line", "to": corner(1.0, 1.0) }, { "kind": "line", "to": corner(-1.0, 1.0) }, { "kind": "close" }], "stroke": { "color": color, "width": 1.5, "screenSpace": true } })
}

fn name_tag(id: String, name: &str, [x, y]: [f64; 2], color: [f64; 4], zoom: f64) -> Value {
    let size = 12.0 / zoom.max(0.0001);
    let content: String = name.chars().take(32).collect();
    json!({ "id": id, "kind": "text", "x": x, "y": y - size * 1.5, "width": size * content.chars().count() as f64 * 0.6, "height": size, "text": { "content": content, "size": size, "fontFamily": "Anta" }, "fill": { "color": color } })
}

/// 🎨️ What the peers put on `page`: their selected frames and their drag in flight, each in their colour under their name.
/// Selections name frames, so they show only on the page that holds them; a drag shows only when its author is on `page`.
pub fn peer_layers(page: &Page, zoom: f64, peers: &[LayoutPeer], locale: semio_plugin::Locale) -> Vec<Value> {
    let mut layers = Vec::new();
    for (index, peer) in peers.iter().enumerate() {
        let color = color(peer.color);
        let mut tagged = None;
        for frame in page.frames.iter().filter(|frame| peer.selected.iter().any(|id| id == frame.id())) {
            let bounds = frame.bounds();
            tagged.get_or_insert([bounds.x, bounds.y]);
            layers.push(outline(format!("layout.peer.{index}.selection.{}", frame.id()), [bounds.x, bounds.y, bounds.width, bounds.height, bounds.rotation], color));
        }
        let ghosts = peer.presence.as_ref().filter(|presence| presence.page_id == page.id).map_or(&[][..], |presence| presence.ghosts.as_slice());
        for (at, ghost) in ghosts.chunks_exact(5).enumerate() {
            tagged.get_or_insert([ghost[0], ghost[1]]);
            layers.push(outline(format!("layout.peer.{index}.drag.{at}"), [ghost[0], ghost[1], ghost[2], ghost[3], ghost[4]], color));
        }
        if let Some(at) = tagged {
            let name = peer.name.clone().unwrap_or_else(|| guest(locale, index + 1));
            layers.push(name_tag(format!("layout.peer.{index}.name"), &name, at, color, zoom));
        }
    }
    layers
}
//#endregion 🔖️Paint

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
