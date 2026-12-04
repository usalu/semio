//! 🪪 `set-product-identity` -- replaces every product identity chain rung with the given three, or removes the chain; the base chain is restored rung by rung at its exact positions.

use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::diff::StepDiff;
use semio_s_artifact_stdio_step_ladder::standards::v_ap214::subsets::base::io::ladder;
use semio_s_artifact_stdio_step_ladder::standards::v_ap214::subsets::base::io::ladder::ProductIdentity;
use crate::standards::v_ap214::subsets::cc5::schema::mutations::{restored, StepCc5Mutation};
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot;

//#region 🔖️Payload
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetProductIdentity {
    pub identity: Option<ProductIdentity>,
}

impl protocol::MutationKind<StepSnapshot, StepCc5Mutation> for SetProductIdentity {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "product-identity", kind: "set-product-identity", record: "SetProductIdentity" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Set the PRODUCT identity chain", "Produktidentitätskette setzen")
    }

    fn target(&self) -> Vec<String> {
        Vec::new()
    }
}

impl protocol::ColdMutationKind<StepSnapshot, StepCc5Mutation> for SetProductIdentity {
    fn diff(&self, base: &StepSnapshot) -> protocol::MutationOutcome<StepDiff> {
        protocol::MutationOutcome::new(ladder::product_identity_diff(base, self.identity.as_ref()))
    }
    fn inverse(&self, base: &StepSnapshot) -> Result<Vec<StepCc5Mutation>, semio_framework_value::ValueError> {
        Ok(restored(ladder::chain_restore_rows(base, self.identity.as_ref())))
    }
}
//#endregion 🔖️Payload
