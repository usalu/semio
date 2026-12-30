//! 🎚️ Persisted configuration and edits for an individual XLSX grid.

use super::WorksheetPin;
use crate::{dsl, protocol};
use semio_framework_dsl_record::{BorrowedDslRecord, BorrowedRecordSpec, RecordSpec, native_encoding::FieldProjectionSource};
use pack::snapshot::{ArtifactDsl, ArtifactPack};
use semio_framework_value::{FromValue, NativeDecodeControl, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ToValue, ValueError, ValueRefusalKind};
use semio_os_kernel as store;
use semio_plugin::{ArtifactOwnedDisposer, ConfigView, Fault, ViewModel, WindowConfigApplyEdit, WindowConfigApplyMutation, WindowConfigMutation, WindowConfigNativePairReceiving, WindowConfigOwner};
use std::mem::{replace, size_of};
use std::sync::Arc;
use store::os_store::codec_registry::native_snapshot::{OriginalArtifactHistoryReadLimits, OriginalArtifactPackReceiving, OriginalArtifactPairFailure, OriginalSnapshotRecordReceiving};
use store::os_store::document_store_owners::{DocumentStoreOwners, DocumentStoreOwnersAdmissionError};
use store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory;

impl ArtifactDsl for WorksheetPin {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;

    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }

    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, rest)| rest);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: Default::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }

    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid worksheet pin envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl ArtifactPack for WorksheetPin {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(Self::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }

    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(Self::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "worksheet pin Pack envelope mismatch").into());
        }
        let (record, _) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(Self::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "worksheet pin Pack envelope mismatch").into());
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }

    fn record_spec() -> Option<RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl store::os_store::serialization::ArtifactStoreSnapshot for WorksheetPin {
    fn reference_snapshot_codec() -> Option<store::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(store::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

impl OriginalArtifactPackReceiving for WorksheetPin {
    type Receiving = OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &NativeDecodeControl<'_>, grant: RetainedCloneGrant) -> Result<Option<(Self::Receiving, RetainedCloneProgress)>, ValueError> {
        Self::Receiving::admit(source, Self::envelope_id(), limits, native, grant)
    }
}

impl store::ConfigRecord for WorksheetPin {}

#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct WorksheetPinDiff {
    pin: Option<WorksheetPin>,
}

impl protocol::MutationDiff<WorksheetPin> for WorksheetPinDiff {}

impl protocol::ColdMutationDiff<WorksheetPin> for WorksheetPinDiff {
    fn absorb(&mut self, other: Self) {
        if other.pin.is_some() {
            self.pin = other.pin;
        }
    }

    fn apply(&self, base: &mut WorksheetPin, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(pin) = &self.pin {
            *base = pin.clone();
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<WorksheetPin> for WorksheetPinDiff {
    fn is_empty(&self) -> bool {
        self.pin.is_none()
    }
}

impl protocol::ColdDiffAlgebra<WorksheetPin> for WorksheetPinDiff {
    fn inverse(&self, base: &WorksheetPin) -> Self {
        Self { pin: self.pin.as_ref().map(|_| base.clone()) }
    }
}

pub use crate::mutations::{SetWorksheetPin, WorksheetPinMutation};

impl protocol::MutationKind<WorksheetPin, WorksheetPinMutation> for SetWorksheetPin {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "worksheet-pin", kind: "set-worksheet-pin", record: "SetWorksheetPin" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Choose Worksheet", "Arbeitsblatt wählen")
    }

    fn target(&self) -> Vec<String> {
        vec!["worksheet-pin".into()]
    }
}

impl protocol::ColdMutationKind<WorksheetPin, WorksheetPinMutation> for SetWorksheetPin {
    fn diff(&self, base: &WorksheetPin) -> protocol::MutationOutcome<WorksheetPinDiff> {
        protocol::MutationOutcome::new(WorksheetPinDiff { pin: (self.relationship_id != base.relationship_id).then(|| WorksheetPin { relationship_id: self.relationship_id.clone() }) })
    }

    fn inverse(&self, base: &WorksheetPin) -> Result<Vec<WorksheetPinMutation>, ValueError> {
        Ok((self.relationship_id != base.relationship_id).then(|| WorksheetPinMutation::SetWorksheetPin(Self { relationship_id: base.relationship_id.clone() })).into_iter().collect())
    }
}

dsl::original_pack_value_operation_receiving!(WorksheetPinMutation, raw);

impl protocol::OpText for WorksheetPinMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_dsl_record::variants_text::parse_op(line)
    }

    fn print_op(&self) -> String {
        semio_framework_dsl_record::variants_text::print_op(self)
    }
}

impl protocol::OpBinary for WorksheetPinMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(store::pack_rt::encode_wire_value(&self.to_value()))
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let malformed = |detail: String| protocol::ProtocolError::Malformed { what: "worksheet pin operation", offset: 0, detail };
        let value = store::pack_rt::decode_wire_value(bytes).map_err(|error| malformed(error.to_string()))?;
        Self::from_value(value).map_err(|error| malformed(error.to_string()))
    }
}

impl WindowConfigApplyMutation<WorksheetPin> for WorksheetPinMutation {
    fn exchange(self, state: &mut WorksheetPin) -> Result<Self, (ValueError, Self)> {
        let Self::SetWorksheetPin(SetWorksheetPin { relationship_id }) = self;
        Ok(Self::SetWorksheetPin(SetWorksheetPin { relationship_id: replace(&mut state.relationship_id, relationship_id) }))
    }

    fn admissible(&self) -> bool {
        let Self::SetWorksheetPin(SetWorksheetPin { relationship_id }) = self;
        relationship_id.as_deref().is_none_or(|id| !id.is_empty() && semio_plugin::UiText::try_from_str(id).is_some())
    }
}

/// 🪟️ Owns the worksheet choice of one addressed table window.
pub struct WorksheetPinOwner;

impl WindowConfigOwner for WorksheetPinOwner {
    const WINDOW_KIND_ID: &'static str = "framework.window.table";
    const SCHEMA: &'static str = "stdio.xlsx.worksheet-pin";
    const MAXIMUM_PUBLICATION_BYTES: usize = 2048;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    type State = WorksheetPin;
    type Mutation = WorksheetPinMutation;
    type Edit = WindowConfigApplyEdit<Self::State, Self::Mutation>;

    fn initial_state_demands() -> Result<RetirementDemand, ValueError> {
        Ok(RetirementDemand { copy_bytes: 2 * size_of::<Self::State>(), depth: 1, ..Default::default() })
    }

    fn initial_state(grant: RetainedCloneGrant) -> Result<(Self::State, RetainedCloneProgress), ValueError> {
        let demand = Self::initial_state_demands()?;
        if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
            return Err(ValueError::literal(ValueRefusalKind::WorkLimit, "worksheet pin birth is not funded"));
        }
        Ok((WorksheetPin::default(), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    fn initial_state_pack_source(state: &Self::State) -> Result<(&dyn FieldProjectionSource, BorrowedRecordSpec), ValueError> {
        Ok((state, WorksheetPin::RECORD))
    }

    fn native_pair_demands() -> Result<RetirementDemand, ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }

    fn admit_native_pair(
        pack: &[u8],
        spr: &[u8],
        limits: protocol::PackLimits,
        history_limits: OriginalArtifactHistoryReadLimits,
        native: &mut NativeDecodeControl<'_>,
        grant: RetainedCloneGrant,
        output: &mut Option<Box<dyn WindowConfigNativePairReceiving<Self::State>>>,
    ) -> Result<RetainedCloneProgress, OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, limits, history_limits, native, grant, output)
    }

    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_receiving()
    }

    fn build_retained_edit() -> Arc<Self::Edit> {
        Arc::new(WindowConfigApplyEdit::new())
    }

    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand {
        semio_plugin::bounded_window_config_preparation_source_birth::<Self>()
    }

    fn build_store_owners(grant: RetainedCloneGrant) -> Result<(DocumentStoreOwners<Self::State, Self::Mutation>, RetainedCloneProgress), DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_store_owners::<Self>(grant)
    }

    fn build_one_item_preparation_factory() -> Arc<dyn ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }

    fn store_disposer_birth() -> Result<RetirementDemand, ValueError> {
        semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
    }

    fn build_store_disposer() -> Box<dyn ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

/// 🪪️ Creates a pin mutation for the exact worksheet grid instance named by the view.
pub fn addressed(view: &ViewModel, pin: WorksheetPin) -> Result<WindowConfigMutation, Fault> {
    let window_id = view.window_id.as_deref().ok_or_else(|| Fault::from("a worksheet pin requires a concrete grid window"))?;
    let kind = view.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
    if kind != Some(WorksheetPinOwner::WINDOW_KIND_ID) {
        return Err(Fault::from("a worksheet pin belongs to a grid window"));
    }
    Ok(WindowConfigMutation::of::<WorksheetPinOwner>(window_id, WorksheetPinMutation::SetWorksheetPin(SetWorksheetPin { relationship_id: pin.relationship_id })))
}

/// 👁️ Reads the option stored for the current worksheet grid.
pub fn current<'a, C>(view: &'a ConfigView<'_, C>) -> Option<&'a WorksheetPin> {
    view.window::<WorksheetPinOwner>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use protocol::{ColdMutation, OpBinary, OpText};

    #[test]
    fn worksheet_choices_round_trip_and_mutate_only_the_addressed_window() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let base = WorksheetPin::default();
        for row in fixture["cases"].as_array().unwrap() {
            let pin = WorksheetPin { relationship_id: row["pin"].as_str().map(str::to_owned) };
            assert_eq!(WorksheetPin::parse_dsl(&pin.print_dsl()).unwrap(), pin);
            assert_eq!(WorksheetPin::decode_pack(&pin.encode_pack()).unwrap(), pin);

            let op = WorksheetPinMutation::SetWorksheetPin(SetWorksheetPin { relationship_id: pin.relationship_id.clone() });
            assert_eq!(WorksheetPinMutation::parse_op(&op.print_op()).unwrap(), op);
            assert_eq!(WorksheetPinMutation::decode_op(&op.encode_op().unwrap()).unwrap(), op);
            let mut next = protocol::apply_diff_cold(op.diff(&base).diff(), &base).unwrap();
            assert_eq!(next, pin);
            for inverse in op.inverse(&base).unwrap() {
                next = protocol::apply_diff_cold(inverse.diff(&next).diff(), &next).unwrap();
            }
            assert_eq!(next, base);
        }

        let mut view = ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_instances = serde_json::from_value(serde_json::json!([
            {"id": "grid-left", "windowKindId": "framework.window.table"},
            {"id": "grid-right", "windowKindId": "framework.window.table"},
            {"id": "navigator", "windowKindId": "framework.window.tree"}
        ]))
        .unwrap();
        view.focused_window_id = Some("grid-left".into());
        assert!(addressed(&view, base.clone()).is_err());
        view.window_id = Some("navigator".into());
        assert!(addressed(&view, base.clone()).is_err());
        view.window_id = Some("grid-right".into());
        assert_eq!(addressed(&view, base).unwrap().window_id, "grid-right");
    }
}
