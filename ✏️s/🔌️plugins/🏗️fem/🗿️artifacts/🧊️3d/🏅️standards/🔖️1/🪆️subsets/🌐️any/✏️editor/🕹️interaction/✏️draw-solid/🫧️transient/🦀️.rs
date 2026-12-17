//! 🫧️ A solid footprint draft belongs to one exact Model window.

use super::FootprintDraft;
use semio_framework_dsl_record_derive::{DslEnum, DslRecord};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{WindowTransientOwner, WindowTransientOwnerBundle};
use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::structure::FemAxis;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq, DslRecord, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(layout = "lines")]
#[artifact(id = "fem.solidfootprintdraft")]
#[value(rename_all = "camelCase", default)]
pub(crate) struct DraftWindow {
    pub(crate) axis: FemAxis,
    pub(crate) coordinate: f64,
    #[dsl(block)]
    pub(crate) draft: FootprintDraft,
}

impl DraftWindow {
    /// 📐️ A drawing keeps its construction plane until it is finished or cancelled.
    pub(crate) fn set_plane_field(&mut self, field: &str, value: &str) -> Result<(), semio_plugin::Fault> {
        if self.draft.rings().next().is_some() {
            return Err(semio_plugin::Fault::from("fem3d.draw-solid.active-plane"));
        }
        let invalid = || semio_plugin::Fault::from("fem3d.draw-solid.plane");
        match field {
            "axis" => self.axis = FemAxis::from_key(value).ok_or_else(invalid)?,
            "coordinate" => self.coordinate = value.trim().parse::<f64>().ok().filter(|value| value.is_finite()).ok_or_else(invalid)?,
            _ => return Err(invalid()),
        }
        Ok(())
    }
}

impl pack::snapshot::ArtifactDsl for DraftWindow {
    const EXTENSION: &'static str = "femsolidfootprintdraft";
    fn envelope_id() -> &'static str { Self::__DSL_ENVELOPE_ID }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(Self::__DSL_ENVELOPE_ID, store::semio_format::Component::Dsl, 1).expect("valid footprint draft envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for DraftWindow {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(Self::__DSL_ENVELOPE_ID, store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(Self::__DSL_ENVELOPE_ID, store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::invariant("footprint draft envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(Self::__DSL_ENVELOPE_ID, store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::invariant("footprint draft envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> { Some(Self::__dsl_spec()) }
}

impl store::os_store::serialization::ArtifactStoreSnapshot for DraftWindow {
    fn reference_snapshot_codec() -> Option<store::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(store::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
pub(crate) struct DraftDiff {
    replacement: Option<DraftWindow>,
}

impl protocol::MutationDiff<DraftWindow> for DraftDiff {}

impl protocol::ColdMutationDiff<DraftWindow> for DraftDiff {
    fn absorb(&mut self, other: Self) { self.replacement = other.replacement.or_else(|| self.replacement.take()); }
    fn apply(&self, base: &mut DraftWindow, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(replacement) = &self.replacement { base.clone_from(replacement); }
        Ok(())
    }
}

impl protocol::DiffAlgebra<DraftWindow> for DraftDiff {
    fn is_empty(&self) -> bool { self.replacement.is_none() }
}

impl protocol::ColdDiffAlgebra<DraftWindow> for DraftDiff {
    fn inverse(&self, base: &DraftWindow) -> Self {
        Self { replacement: self.replacement.as_ref().map(|_| base.clone()) }
    }
}

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-footprint-draft")]
#[mutation_leaf(contract = ::protocol)]
pub(crate) struct SetDraft {
    #[dsl(block)]
    pub(crate) window: DraftWindow,
}

#[derive(Clone, Debug, PartialEq, DslEnum, ToValue, FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = DraftWindow, diff = DraftDiff, schema = "fem.solidfootprintdraft", reference = DraftWindow, reference_diff = DraftDiff)]
pub(crate) enum DraftMutation {
    #[dsl(key = "set-footprint-draft")]
    SetDraft(SetDraft),
}

impl protocol::MutationKind<DraftWindow, DraftMutation> for SetDraft {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {
        verb: "set", entity: "solid-footprint-draft", kind: "set-footprint-draft", record: "SetDraft",
    };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Update Solid Footprint Draft", "Entwurf des Volumenkörperumrisses bearbeiten")
    }
    fn target(&self) -> Vec<String> { vec!["footprint".into()] }
}

impl protocol::ColdMutationKind<DraftWindow, DraftMutation> for SetDraft {
    fn diff(&self, base: &DraftWindow) -> protocol::MutationOutcome<DraftDiff> {
        if base == &self.window { return protocol::MutationOutcome::empty(); }
        protocol::MutationOutcome::new(DraftDiff { replacement: Some(self.window.clone()) })
    }
    fn inverse(&self, base: &DraftWindow) -> Result<Vec<DraftMutation>, semio_framework_value::ValueError> {
        Ok(vec![Self { window: base.clone() }.into()])
    }
}

pub(crate) struct DraftOwner;

fn draft_footprint(mutation: &DraftMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let DraftMutation::SetDraft(next) = mutation;
    let draft = &next.window.draft;
    let maximum = super::footprint::MAXIMUM_POINTS;
    if draft.closed.len() > maximum / 3 || draft.open.len() > maximum { return Err("footprint draft exceeds its point limit".into()); }
    let mut points = draft.open.len();
    let mut retained = draft.closed.capacity().checked_mul(size_of::<super::footprint::Ring>())
        .and_then(|bytes| draft.open.capacity().checked_mul(size_of::<[f64; 2]>()).and_then(|open| bytes.checked_add(open)))
        .and_then(|bytes| bytes.checked_add(size_of::<DraftMutation>()))
        .ok_or_else(|| "footprint draft allocation quote overflows".to_string())?;
    for ring in &draft.closed {
        if ring.len() < 3 { return Err("footprint draft contains an incomplete closed ring".into()); }
        points = points.checked_add(ring.len()).ok_or_else(|| "footprint draft point count overflows".to_string())?;
        if points > maximum { return Err("footprint draft exceeds its point limit".into()); }
        retained = ring.capacity().checked_mul(size_of::<[f64; 2]>()).and_then(|bytes| retained.checked_add(bytes))
            .ok_or_else(|| "footprint draft allocation quote overflows".to_string())?;
    }
    Ok(store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(retained))
}

impl WindowTransientOwner for DraftOwner {
    const WINDOW_KIND_ID: &'static str = super::super::window_model::FEM3D_WINDOW_MODEL;
    type State = DraftWindow;
    type Mutation = DraftMutation;

    fn owners_birth_demands() -> semio_framework_value::RetirementDemand {
        semio_plugin::transfer_owners_birth_demands::<Self::State, Self::Mutation>()
    }
    fn build_owners() -> WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        let state: Arc<dyn store::ArtifactOwnedValueRetirementFactory<DraftWindow>> =
            Arc::new(semio_framework_value::OwnedValueRetirementFactory::<DraftWindow>::default());
        let mutation: Arc<dyn store::ArtifactOwnedValueRetirementFactory<DraftMutation>> =
            Arc::new(semio_framework_value::OwnedValueRetirementFactory::<DraftMutation>::default());
        let preparation = Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(
            draft_footprint,
            |DraftMutation::SetDraft(next)| next.window,
            state.clone(),
            mutation.clone(),
        ));
        WindowTransientOwnerBundle::new(preparation, state, mutation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pack::snapshot::{ArtifactDsl, ArtifactPack};
    use protocol::ColdMutation;

    fn example() -> DraftWindow {
        DraftWindow { draft: FootprintDraft {
            closed: vec![vec![[0.0, 0.0], [4.0, 0.0], [0.0, 4.0]]],
            open: vec![[1.0, 1.0], [1.5, 1.0]],
        }, ..DraftWindow::default() }
    }

    #[test]
    fn draft_window_round_trips_nested_rings_through_text_and_pack() {
        let value = example();
        let text = value.print_dsl();
        assert_eq!(DraftWindow::parse_dsl(&text).unwrap(), value);
        let bytes = value.encode_pack_with(&Default::default()).unwrap();
        assert_eq!(DraftWindow::decode_pack_with(&bytes, &Default::default()).unwrap(), value);
        assert_eq!(DraftWindow::decode_pack_from_source(bytes.as_slice(), &Default::default()).unwrap(), value);
        assert!(DraftWindow::decode_pack_from_source(&bytes[..bytes.len() - 1], &Default::default()).is_err());
    }

    #[test]
    fn draft_transfer_refuses_unbounded_or_incomplete_rings() {
        let mutation = DraftMutation::SetDraft(SetDraft { window: example() });
        let footprint = draft_footprint(&mutation).unwrap();
        assert!(footprint.is_admissible());
        let DraftMutation::SetDraft(mut change) = mutation;
        change.window.draft.open = vec![[0.0, 0.0]; super::super::footprint::MAXIMUM_POINTS + 1];
        assert!(draft_footprint(&DraftMutation::SetDraft(change)).is_err());
        let mut incomplete = example();
        incomplete.draft.closed[0].pop();
        assert!(draft_footprint(&DraftMutation::SetDraft(SetDraft { window: incomplete })).is_err());
    }

    #[test]
    fn draft_mutation_and_inverse_restore_the_exact_window() {
        let before = DraftWindow::default();
        let expected = example();
        let operation: DraftMutation = SetDraft { window: expected.clone() }.into();
        let applied = protocol::apply_diff_cold(operation.diff(&before).diff(), &before).unwrap();
        assert_eq!(applied, expected);
        let inverse = operation.inverse(&before).unwrap();
        let restored = protocol::apply_diff_cold(inverse[0].diff(&applied).diff(), &applied).unwrap();
        assert_eq!(restored, before);
    }
}
