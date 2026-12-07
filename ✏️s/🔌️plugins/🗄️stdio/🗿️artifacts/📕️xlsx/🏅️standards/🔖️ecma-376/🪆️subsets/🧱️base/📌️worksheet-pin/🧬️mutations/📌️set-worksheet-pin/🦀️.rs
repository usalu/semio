//! 📌️ Mutation payload for choosing one worksheet.

use crate::dsl;
use semio_framework_value::{FromValue, ToValue};

#[derive(
    Clone,
    Debug,
    PartialEq,
    ToValue,
    FromValue,
    semio_framework_dsl_record_derive::DslRecord,
    dsl::MutationLeaf,
    semio_framework_value::RetireOwned,
    semio_framework_value::CanonicalJsonTree,
    semio_framework_value::RetainedClone,
    semio_framework_value::NativeReceive,
)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-worksheet-pin")]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct SetWorksheetPin {
    #[value(default)]
    pub(crate) relationship_id: Option<String>,
}

