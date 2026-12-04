//! 🏷️ `set-file-schema` -- declares exactly the given schema names in `FILE_SCHEMA`; the prior declaration is restored verbatim.

use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::diff::StepDiff;
use semio_s_artifact_stdio_step_ladder::standards::v_ap214::subsets::base::io::ladder;
use crate::standards::v_ap214::subsets::cc2::schema::mutations::{rejected, StepCc2Mutation, CLASS};
use semio_s_artifact_stdio_step_snapshot::standards::v_ap214::subsets::base::schema::snapshot::StepSnapshot;

//#region 🔖️Payload
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
pub struct SetFileSchema {
    pub schemas: Vec<String>,
}

impl protocol::MutationKind<StepSnapshot, StepCc2Mutation> for SetFileSchema {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "set", entity: "file-schema", kind: "set-file-schema", record: "SetFileSchema" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set FILE_SCHEMA to [{}]", self.schemas.join(", ")), &format!("FILE_SCHEMA auf [{}] setzen", self.schemas.join(",")))
    }

    fn target(&self) -> Vec<String> {
        self.schemas.clone()
    }
}

impl protocol::ColdMutationKind<StepSnapshot, StepCc2Mutation> for SetFileSchema {
    fn diff(&self, base: &StepSnapshot) -> protocol::MutationOutcome<StepDiff> {
        match ladder::file_schema_diff(base, CLASS, &self.schemas) {
            Ok(diff) => protocol::MutationOutcome::new(diff),
            Err(message) => rejected(message),
        }
    }
    fn inverse(&self, base: &StepSnapshot) -> Result<Vec<StepCc2Mutation>, semio_framework_value::ValueError> {
        Ok(vec![StepCc2Mutation::SetFileSchema(SetFileSchema { schemas: base.header.file_schema.schemas.clone() })])
    }
}
//#endregion 🔖️Payload
