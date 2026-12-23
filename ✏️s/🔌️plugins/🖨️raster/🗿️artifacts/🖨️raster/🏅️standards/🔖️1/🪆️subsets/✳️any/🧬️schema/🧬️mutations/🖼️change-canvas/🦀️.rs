//! 🖼️ Guarded, undoable changes of the rectangle that export and composite cover.
use semio_s_artifact_raster_raster_diff::{RasterDiff};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_model::RasterCanvas;
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeCanvas {
    pub expected: RasterCanvas,
    pub canvas: RasterCanvas,
}
/// 🚧️ Refuses a rectangle no compositor can cover, then a document whose canvas moved on.
pub fn validate(payload: &ChangeCanvas, base: &RasterSnapshot) -> Result<(), protocol::OutcomeCode> {
    payload.canvas.validate().map_err(|_| protocol::OutcomeCode::Invariant)?;
    if base.canvas != payload.expected { return Err(protocol::OutcomeCode::TargetMismatch); }
    Ok(())
}
impl<Op> protocol::MutationKind<RasterSnapshot, Op> for ChangeCanvas where Op: protocol::Mutation<RasterSnapshot, Diff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_canvas::ChangeCanvas> {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "change", entity: "canvas", kind: "change-canvas", record: "ChangedCanvas" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Change canvas", "Arbeitsfläche ändern")
    }
    fn target(&self) -> Vec<String> {
        vec!["canvas".into()]
    }
}

impl<Op> protocol::ColdMutationKind<RasterSnapshot, Op> for ChangeCanvas where Op: protocol::ColdMutation<RasterSnapshot, ReferenceDiff = semio_s_artifact_raster_raster_diff::RasterDiff> + From<crate::change_canvas::ChangeCanvas> {
    fn diff(&self, base: &RasterSnapshot) -> protocol::MutationOutcome<RasterDiff> {
        if let Err(reason) = self.canvas.validate() {
            return protocol::MutationOutcome::fatal("mutation.invariant", reason, ["canvas".to_string()]);
        }
        if let Err(code) = validate(self, base) {
            return protocol::MutationOutcome::refuse(code, "The canvas changed before this edit.", ["canvas".to_string()]);
        }
        if self.canvas == base.canvas {
            return protocol::MutationOutcome::empty().warning("mutation.no-op", "The canvas already has this rectangle.");
        }
        protocol::MutationOutcome::new(RasterDiff { canvas: Some(self.canvas), ..Default::default() })
    }
    fn inverse(&self, base: &RasterSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        Ok(if validate(self, base).is_err() || self.canvas == base.canvas { Vec::new() } else { vec![Op::from(Self { expected: self.canvas, canvas: base.canvas })] })
    }
}
