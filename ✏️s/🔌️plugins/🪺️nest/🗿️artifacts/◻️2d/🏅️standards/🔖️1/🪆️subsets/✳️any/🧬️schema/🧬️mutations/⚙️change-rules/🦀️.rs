//! ⚙️ `change-rules`: Applies one guarded rule field.

use crate::diff::Nest2dDiff;
use crate::schema::snapshot::{Nest2dRules, Nest2dSnapshot, Nest2dObjective, Nest2dCorner, Nest2dLinearSnapshot};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};

/// 🧷️ One guarded rule field transition.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum RuleFieldEdit {
    Spacing { expected: f64, replacement: f64 },
    Kerf { expected: f64, replacement: f64 },
    Objective { expected: Nest2dObjective, replacement: Nest2dObjective },
    PartInHole { expected: bool, replacement: bool },
    CommonLine { expected: bool, replacement: bool },
    Guillotine { expected: bool, replacement: bool },
    StartCorner { expected: Nest2dCorner, replacement: Nest2dCorner },
    WorkLimit { expected: Option<u64>, replacement: Option<u64> },
    Seed { expected: u64, replacement: u64 },
    SearchLanes { expected: Option<u32>, replacement: Option<u32> },
    CurveTolerance { expected: Option<f64>, replacement: Option<f64> },
    Linear { expected: Option<Nest2dLinearSnapshot>, replacement: Option<Nest2dLinearSnapshot> },
}

impl RuleFieldEdit {
    /// ↩️ Swaps the guarded values.
    pub fn inverse(&self) -> Self {
        match self {
            Self::Spacing { expected, replacement } => Self::Spacing { expected: replacement.clone(), replacement: expected.clone() },
            Self::Kerf { expected, replacement } => Self::Kerf { expected: replacement.clone(), replacement: expected.clone() },
            Self::Objective { expected, replacement } => Self::Objective { expected: replacement.clone(), replacement: expected.clone() },
            Self::PartInHole { expected, replacement } => Self::PartInHole { expected: replacement.clone(), replacement: expected.clone() },
            Self::CommonLine { expected, replacement } => Self::CommonLine { expected: replacement.clone(), replacement: expected.clone() },
            Self::Guillotine { expected, replacement } => Self::Guillotine { expected: replacement.clone(), replacement: expected.clone() },
            Self::StartCorner { expected, replacement } => Self::StartCorner { expected: replacement.clone(), replacement: expected.clone() },
            Self::WorkLimit { expected, replacement } => Self::WorkLimit { expected: replacement.clone(), replacement: expected.clone() },
            Self::Seed { expected, replacement } => Self::Seed { expected: replacement.clone(), replacement: expected.clone() },
            Self::SearchLanes { expected, replacement } => Self::SearchLanes { expected: replacement.clone(), replacement: expected.clone() },
            Self::CurveTolerance { expected, replacement } => Self::CurveTolerance { expected: replacement.clone(), replacement: expected.clone() },
            Self::Linear { expected, replacement } => Self::Linear { expected: replacement.clone(), replacement: expected.clone() },
        }
    }
}

//#region 🔖️ChangeRules
/// ⚙️ Changes one rule field while preserving concurrent edits.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChangeRules {
    pub edit: RuleFieldEdit,
}

impl ChangeRules {
    /// 🧷️ Captures the specified rule field transition.
    pub fn between(before: &Nest2dRules, after: &Nest2dRules, field: &str) -> Option<Self> {
        let edit = match field {
            "spacing" => RuleFieldEdit::Spacing { expected: before.spacing.clone(), replacement: after.spacing.clone() },
            "kerf" => RuleFieldEdit::Kerf { expected: before.kerf.clone(), replacement: after.kerf.clone() },
            "objective" => RuleFieldEdit::Objective { expected: before.objective.clone(), replacement: after.objective.clone() },
            "partInHole" => RuleFieldEdit::PartInHole { expected: before.part_in_hole.clone(), replacement: after.part_in_hole.clone() },
            "commonLine" => RuleFieldEdit::CommonLine { expected: before.common_line.clone(), replacement: after.common_line.clone() },
            "guillotine" => RuleFieldEdit::Guillotine { expected: before.guillotine.clone(), replacement: after.guillotine.clone() },
            "startCorner" => RuleFieldEdit::StartCorner { expected: before.start_corner.clone(), replacement: after.start_corner.clone() },
            "workLimit" => RuleFieldEdit::WorkLimit { expected: before.work_limit.clone(), replacement: after.work_limit.clone() },
            "seed" => RuleFieldEdit::Seed { expected: before.seed.clone(), replacement: after.seed.clone() },
            "searchLanes" => RuleFieldEdit::SearchLanes { expected: before.search_lanes.clone(), replacement: after.search_lanes.clone() },
            "curveTolerance" => RuleFieldEdit::CurveTolerance { expected: before.curve_tolerance.clone(), replacement: after.curve_tolerance.clone() },
            "linearEnabled" => RuleFieldEdit::Linear { expected: before.linear.clone(), replacement: after.linear.clone() },
            _ => return None,
        };
        Some(Self { edit })
    }
}

impl<Op> MutationKind<Nest2dSnapshot, Op> for ChangeRules
where
    Op: protocol::Mutation<Nest2dSnapshot, Diff = Nest2dDiff> + From<ChangeRules>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "rules", kind: "change-rules", record: "ChangedRules" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&"Change nesting rules".to_string(), &"Verschachtelungsregeln ändern".to_string())
    }

    fn target(&self) -> Vec<String> {
        vec!["rules".to_string()]
    }
}

impl<Op> protocol::ColdMutationKind<Nest2dSnapshot, Op> for ChangeRules
where
    Op: protocol::ColdMutation<Nest2dSnapshot, ReferenceDiff = Nest2dDiff> + From<ChangeRules>,
{
    fn diff(&self, base: &Nest2dSnapshot) -> protocol::MutationOutcome<Nest2dDiff> {
        super::diff::diff(self, base)
    }

    fn inverse(&self, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️ChangeRules
