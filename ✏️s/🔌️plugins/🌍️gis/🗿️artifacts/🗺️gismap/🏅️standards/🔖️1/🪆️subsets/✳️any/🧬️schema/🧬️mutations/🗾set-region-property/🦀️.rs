//! 🗾 `set-region-property` mutation payload — sets one property of a region feature's payload object.
//! The property edit is addressed by key inside the region's opaque payload object; the diff carries that one property
//! only, never the whole payload (`replace-region-data` stays the whole-payload gesture).

use crate::diff::GisMapDiff;
use crate::GisMapSnapshot;
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
#[cfg(test)]
use serde::{Deserialize, Serialize};

//#region 🔹Payload
/// 🗾 Sets `key` to `value` in the payload of the `regions` entry addressed by `feature` (in place when the key exists, otherwise inserted before `before`, appended without one). Diff/inverse delegate to the sibling `🔺️diff`/`↩️inverse` leaves.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, dsl::MutationLeaf, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(test, derive(Serialize, Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[cfg_attr(test, serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(keyword = "set-region-property")]
pub struct SetRegionProperty {
    pub feature: String,
    pub key: String,
    pub value: semio_framework_value::DslValue,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(test, serde(default, skip_serializing_if = "Option::is_none"))]
    pub before: Option<String>,
}

impl<Op> MutationKind<GisMapSnapshot, Op> for SetRegionProperty
where
    Op: protocol::Mutation<GisMapSnapshot, Diff = GisMapDiff> + From<SetRegionProperty> + From<crate::standards::v1::subsets::any::schema::mutations::remove_region_property::RemoveRegionProperty>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "region-property", kind: "set-region-property", record: "RegionPropertySet" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Set property \"{}\" of region \"{}\"", self.key, self.feature), &format!("Eigenschaft \"{}\" von Region \"{}\" setzen", self.key, self.feature))
    }
}

impl<Op> protocol::ColdMutationKind<GisMapSnapshot, Op> for SetRegionProperty
where
    Op: protocol::ColdMutation<GisMapSnapshot, ReferenceDiff = GisMapDiff> + From<SetRegionProperty> + From<crate::standards::v1::subsets::any::schema::mutations::remove_region_property::RemoveRegionProperty>,
{
    fn diff(&self, base: &GisMapSnapshot) -> protocol::MutationOutcome<GisMapDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &GisMapSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔹Payload
