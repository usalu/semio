//! 🫧️ Ephemeral physical selection of one Rewriting Board window.

use crate::editor::rewriting::ids::*;
use semio_plugin::{Fault, WindowTransientMutation, WindowTransientOwner, WindowTransientOwnerBundle, WindowTransientSnapshot};

#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_os_kernel::DslArtifact, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
#[dsl(layout = "lines")]
#[artifact(id = "trinity.rewritingboardselection")]
pub struct BoardWindowSelection {
    pub ids: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct BoardWindowSelectionDiff {
    pub ids: Option<Vec<String>>,
}

impl protocol::MutationDiff<BoardWindowSelection> for BoardWindowSelectionDiff {}
impl protocol::ColdMutationDiff<BoardWindowSelection> for BoardWindowSelectionDiff {
    fn absorb(&mut self, other: Self) { if other.ids.is_some() { self.ids = other.ids; } }
    fn apply(&self, next: &mut BoardWindowSelection, _: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(ids) = &self.ids { next.ids.clone_from(ids); }
        Ok(())
    }
}
impl protocol::DiffAlgebra<BoardWindowSelection> for BoardWindowSelectionDiff {
    fn is_empty(&self) -> bool { self.ids.is_none() }
}
impl protocol::ColdDiffAlgebra<BoardWindowSelection> for BoardWindowSelectionDiff {
    fn inverse(&self, base: &BoardWindowSelection) -> Self { Self { ids: self.ids.as_ref().map(|_| base.ids.clone()) } }
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = BoardWindowSelection, diff = BoardWindowSelectionDiff, schema = "trinity.rewritingboardselection", reference = BoardWindowSelection, reference_diff = BoardWindowSelectionDiff)]
pub enum BoardWindowSelectionMutation {
    #[dsl(key = "set-selection")]
    SetSelection(SetSelection),
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-selection")]
#[mutation_leaf(contract = ::protocol)]
pub struct SetSelection { pub ids: Vec<String> }

impl protocol::MutationKind<BoardWindowSelection, BoardWindowSelectionMutation> for SetSelection {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "board-window-selection", kind: "set-selection", record: "SetSelection" };
    fn label(&self) -> semio_ui_locale::LocalizedLabel { semio_ui_locale::LocalizedLabel::native("Set Board Selection", "Boardauswahl setzen") }
    fn target(&self) -> Vec<String> { vec!["ids".into()] }
}
impl protocol::ColdMutationKind<BoardWindowSelection, BoardWindowSelectionMutation> for SetSelection {
    fn diff(&self, base: &BoardWindowSelection) -> protocol::MutationOutcome<BoardWindowSelectionDiff> {
        if base.ids == self.ids { return protocol::MutationOutcome::empty().warning("mutation.no-op", "The Board selection already holds that value."); }
        protocol::MutationOutcome::new(BoardWindowSelectionDiff { ids: Some(self.ids.clone()) })
    }
    fn inverse(&self, base: &BoardWindowSelection) -> Result<Vec<BoardWindowSelectionMutation>, semio_framework_value::ValueError> {
        Ok(vec![Self { ids: base.ids.clone() }.into()])
    }
}

impl pack::snapshot::ArtifactDsl for BoardWindowSelection {
    const EXTENSION: &'static str = "rewritingboardselection";
    fn envelope_id() -> &'static str { Self::__DSL_ENVELOPE_ID }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_diagnostic::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid selection envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}
impl pack::snapshot::ArtifactPack for BoardWindowSelection {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Board selection pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Board selection pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> { Some(Self::__dsl_spec()) }
}
impl store::os_store::serialization::ArtifactStoreSnapshot for BoardWindowSelection {
    fn reference_snapshot_codec() -> Option<store::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> { Some(store::os_store::serialization::reference_snapshot_codec::<Self>()) }
}
impl protocol::OpText for BoardWindowSelectionMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> { semio_framework_dsl_record::variants_text::parse_op(line) }
    fn print_op(&self) -> String { semio_framework_dsl_record::variants_text::print_op(self) }
}
impl protocol::OpBinary for BoardWindowSelectionMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { dsl::variants_binary::encode_op(self) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> { dsl::variants_binary::decode_op(bytes) }
}

fn footprint(mutation: &BoardWindowSelectionMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let BoardWindowSelectionMutation::SetSelection(selection) = mutation;
    let capacity = selection.ids.capacity().checked_mul(size_of::<String>()).ok_or_else(|| "Board selection is too large".to_owned())?;
    let base = size_of::<BoardWindowSelection>().checked_add(capacity).ok_or_else(|| "Board selection is too large".to_owned())?;
    let bytes = selection.ids.iter().try_fold(base, |sum, id| sum.checked_add(id.capacity())).ok_or_else(|| "Board selection is too large".to_owned())?;
    if bytes > store::os_store::one_item::ARTIFACT_STORE_ONE_ITEM_MAXIMUM_BYTES { return Err("Board selection is too large".into()); }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(bytes))
}
fn transfer(mutation: BoardWindowSelectionMutation) -> BoardWindowSelection {
    let BoardWindowSelectionMutation::SetSelection(selection) = mutation;
    BoardWindowSelection { ids: selection.ids }
}

macro_rules! owner {
    ($name:ident, $kind:ident) => {
        pub struct $name;
        impl WindowTransientOwner for $name {
            const WINDOW_KIND_ID: &'static str = $kind;
            type State = BoardWindowSelection;
            type Mutation = BoardWindowSelectionMutation;
            fn owners_birth_demands() -> semio_framework_value::RetirementDemand { semio_plugin::transfer_owners_birth_demands::<Self::State, Self::Mutation>() }
            fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation> {
                let state = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::State>::default());
                let mutation = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::Mutation>::default());
                let preparation = std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(footprint, transfer, state.clone(), mutation.clone()));
                WindowTransientOwnerBundle::new(preparation, state, mutation)
            }
        }
    };
}
owner!(LhsSelectionOwner, TRINITY_REWRITING_PLAY_WINDOW_LHS);
owner!(RhsSelectionOwner, TRINITY_REWRITING_PLAY_WINDOW_RHS);
owner!(BeforeSelectionOwner, TRINITY_REWRITING_PLAY_WINDOW_BEFORE);

pub fn register(registry: &mut semio_plugin::WindowTransientOwnerRegistry) -> Result<(), Fault> {
    registry.register::<LhsSelectionOwner>()?;
    registry.register::<RhsSelectionOwner>()?;
    registry.register::<BeforeSelectionOwner>()
}

pub fn read(snapshot: Option<&WindowTransientSnapshot>) -> Option<&BoardWindowSelection> {
    let snapshot = snapshot?;
    snapshot.get::<LhsSelectionOwner>().or_else(|| snapshot.get::<RhsSelectionOwner>()).or_else(|| snapshot.get::<BeforeSelectionOwner>())
}

/// 🪟️ Resolves the mounted owner of a toolbar action with an implicit selection.
pub(crate) fn toolbar_selection_target<'a>(
    command: &crate::editor::rewriting::TrinityRewritingCommand,
    view: Option<&'a semio_plugin::ViewModel>,
) -> Result<Option<(&'a str, &'static str)>, Fault> {
    use crate::editor::rewriting::TrinityRewritingCommand as Command;
    let before = matches!(command, Command::RuleFromSelection { ids } if ids.is_empty());
    let side = match command {
        Command::DeleteElements { side, ids } | Command::AddConnected { side, ids, .. } | Command::ConnectSelected { side, ids } if ids.is_empty() => Some(side.as_str()),
        Command::SetRole { ids, .. } if ids.is_empty() => None,
        _ if before => None,
        _ => return Ok(None),
    };
    let Some(view) = view else { return Ok(None) };
    let Some(id) = view.window_id.as_deref() else { return Ok(None) };
    let window = view.window_instances.iter().find(|window| window.id == id).ok_or_else(|| Fault::from("rule toolbar window no longer exists"))?;
    if before {
        return Ok((window.window_kind_id == TRINITY_REWRITING_PLAY_WINDOW_BEFORE).then_some((id, TRINITY_REWRITING_PLAY_WINDOW_BEFORE)));
    }
    let kind = match window.window_kind_id.as_str() {
        TRINITY_REWRITING_PLAY_WINDOW_LHS => TRINITY_REWRITING_PLAY_WINDOW_LHS,
        TRINITY_REWRITING_PLAY_WINDOW_RHS => TRINITY_REWRITING_PLAY_WINDOW_RHS,
        _ => return Ok(None),
    };
    if let Some(side) = side {
        let expected = match side {
            "" | "left" => TRINITY_REWRITING_PLAY_WINDOW_LHS,
            "right" => TRINITY_REWRITING_PLAY_WINDOW_RHS,
            _ => return Err(Fault::from("rule toolbar side is invalid")),
        };
        if kind != expected { return Err(Fault::from("rule toolbar side does not match its window")); }
    }
    Ok(Some((id, kind)))
}

pub fn addressed(window_id: &str, kind: &str, ids: Vec<String>) -> Result<WindowTransientMutation, Fault> {
    let mutation = BoardWindowSelectionMutation::SetSelection(SetSelection { ids });
    match kind {
        TRINITY_REWRITING_PLAY_WINDOW_LHS => Ok(WindowTransientMutation::of::<LhsSelectionOwner>(window_id, mutation)),
        TRINITY_REWRITING_PLAY_WINDOW_RHS => Ok(WindowTransientMutation::of::<RhsSelectionOwner>(window_id, mutation)),
        TRINITY_REWRITING_PLAY_WINDOW_BEFORE => Ok(WindowTransientMutation::of::<BeforeSelectionOwner>(window_id, mutation)),
        _ => Err(Fault::from("Rewriting selection requires a graph window")),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
