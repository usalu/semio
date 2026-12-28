//! 💔 Puzzle2d mutation — `DisconnectKindCompatibility`: revokes one kind-id pair's link allowance.

use crate::standards::v1::subsets::any::schema::mutations::connect_kind_compatibility::ConnectKindCompatibility;
use semio_framework_value::paged::PagedUtf8;

use crate::standards::v1::subsets::any::schema::diff::{Puzzle2dDiff, Puzzle2dKindCompatibilityKey};
use crate::standards::v1::subsets::any::schema::records::{Puzzle2dCompatibilityIdentity, Puzzle2dKindCompatibility};
use crate::Puzzle2dSnapshot;

//#region 🔖️Mutation
/// 💔 `disconnect-kind-compatibility` payload.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "disconnect-kind-compatibility")]
pub struct DisconnectKindCompatibility {
    pub source: PagedUtf8<{ usize::MAX }>,
    pub target: PagedUtf8<{ usize::MAX }>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub catalog_id: Option<PagedUtf8<{ usize::MAX }>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub rule_id: Option<PagedUtf8<{ usize::MAX }>>,
}

impl DisconnectKindCompatibility {
    /// 🛂️ Checks that an authored target has both a catalog and a rule ID.
    pub fn ownership_error(&self) -> Option<&'static str> {
        let valid = match (&self.catalog_id, &self.rule_id) {
            (None, None) => true,
            (Some(catalog), Some(id)) => !catalog.is_empty() && !id.is_empty(),
            _ => false,
        };
        (!valid).then_some("an authored compatibility rule needs both a catalog ID and a rule ID")
    }

    /// 🔑️ Resolves the targeted catalog rule or ambient pair.
    pub fn identity(&self) -> Puzzle2dCompatibilityIdentity<'_> {
        Puzzle2dCompatibilityIdentity::from_parts(&self.source, &self.target, self.catalog_id.as_ref(), self.rule_id.as_ref())
    }

    /// 🧾️ Borrows the catalog ID only for a complete authored target.
    pub fn key(&self) -> Puzzle2dKindCompatibilityKey {
        Puzzle2dKindCompatibilityKey {
            source: self.source.clone(),
            target: self.target.clone(),
            catalog_id: self.catalog_id.clone(),
            rule_id: self.rule_id.clone(),
        }
    }
}

/// 🏗️ Disconnects the authored row or ambient pair addressed by the supplied record.
pub fn disconnect_kind_compatibility<Op: From<DisconnectKindCompatibility>>(row: &Puzzle2dKindCompatibility) -> Op {
    Op::from(DisconnectKindCompatibility {
        source: row.source.clone(),
        target: row.target.clone(),
        catalog_id: row.catalog_id.clone(),
        rule_id: row.catalog_id.as_ref().and(row.id.clone()),
    })
}

impl<Op> protocol::MutationKind<Puzzle2dSnapshot, Op> for DisconnectKindCompatibility
where
    Op: protocol::Mutation<Puzzle2dSnapshot, Diff = Puzzle2dDiff> + From<DisconnectKindCompatibility> + From<ConnectKindCompatibility>,
 {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "disconnect", entity: "kind-compatibility", kind: "disconnect-kind-compatibility", record: "DisconnectedKindCompatibility" };



    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Disconnect kind compatibility \"{}\" -> \"{}\"", self.source, self.target), &format!("Artkompatibilität \"{}\" -> \"{}\" aufheben", self.source, self.target))
    }
    fn target(&self) -> Vec<String> {
        vec![self.source.to_string_owner(), self.target.to_string_owner()]
    }

}
impl<Op> protocol::ColdMutationKind<Puzzle2dSnapshot, Op> for DisconnectKindCompatibility
where
    Op: protocol::ColdMutation<Puzzle2dSnapshot, ReferenceDiff = Puzzle2dDiff> + From<DisconnectKindCompatibility> + From<ConnectKindCompatibility>,
 {
fn diff(&self, base: &Puzzle2dSnapshot) -> protocol::MutationOutcome<Puzzle2dDiff> {
        super::diff::diff(self, base)
    }
fn inverse(&self, base: &Puzzle2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        super::inverse::inverse(self, base)?
    
    })
}
}
//#endregion 🔖️Mutation
