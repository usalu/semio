//! 📏️ Guarded, undoable changes of the persisted guide lines.
use semio_s_artifact_raster_raster_diff::{RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::{validate_raster_guides, RasterGuide};
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeGuides {
    pub expected: Vec<RasterGuide>,
    pub guides: Vec<RasterGuide>,
}
/// 🚧️ Refuses an unusable guide list, then a document whose guides moved on.
pub fn validate(payload: &ChangeGuides, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    validate_raster_guides(&payload.guides).map_err(|_| protocol::OutcomeCode::Invariant)?;
    if base.guides != payload.expected { return Err(protocol::OutcomeCode::TargetMismatch); }
    Ok(())
}
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeGuides where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_guides::ChangeGuides> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "guides", kind: "change-guides", record: "ChangedGuides" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change guides", "Hilfslinien ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["guides".into()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeGuides where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_guides::ChangeGuides> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        if let Err(reason) = validate_raster_guides(&self.guides) {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, ["guides".to_string()]);
        }
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "The guides changed before this edit.", ["guides".to_string()]);
        }
        if self.guides == base.guides {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already has these guides.");
        }
        protocol::MutationOutcome::new(RasterDiff { guides: Some(self.guides.clone()), ..Default::default() })
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(if validate(self, base).is_err() || self.guides == base.guides { Vec::new() } else { vec![Op::from(Self { expected: self.guides.clone(), guides: base.guides.clone() })] })
    }
}
