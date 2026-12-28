//! 🤝 Puzzle2d mutation — `ConnectKindCompatibility`: allows one kind-id pair to link.

use crate::standards::v1::subsets::any::schema::mutations::disconnect_kind_compatibility::DisconnectKindCompatibility;
use semio_framework_value::paged::PagedUtf8;

use crate::standards::v1::subsets::any::schema::diff::Puzzle2dDiff;
use {crate::standards::v1::subsets::any::schema::records::{Puzzle2dCompatSpecificity, Puzzle2dCompatibilityIdentity, Puzzle2dKindCompatibility}, crate::Puzzle2dSnapshot};

//#region 🔖️Mutation
/// 🤝 Connects a kind pair or updates its authored rule in place.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslOwnedReceiving, dsl::MutationLeaf, semio_framework_value::RetainedClone, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner=semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "testkit"), derive(serde::Serialize, serde::Deserialize))]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
#[cfg_attr(any(test, feature = "testkit"), serde(rename_all = "camelCase"))]
#[dsl(keyword = "connect-kind-compatibility")]
pub struct ConnectKindCompatibility {
    pub source: PagedUtf8<{ usize::MAX }>,
    pub target: PagedUtf8<{ usize::MAX }>,
    pub bidirectional: bool,
    pub important: bool,
    pub specificity: Puzzle2dCompatSpecificity,
    pub index: Option<usize>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub id: Option<PagedUtf8<{ usize::MAX }>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(any(test, feature = "testkit"), serde(default, skip_serializing_if = "Option::is_none"))]
    pub catalog_id: Option<PagedUtf8<{ usize::MAX }>>,
}

impl ConnectKindCompatibility {
    /// 🛂️ Checks that an authored target has both a catalog and a rule ID.
    pub fn ownership_error(&self) -> Option<&'static str> {
        let valid = self.catalog_id.as_ref().is_none_or(|catalog| !catalog.is_empty() && self.id.as_ref().is_some_and(|id| !id.is_empty()));
        (!valid).then_some("an authored compatibility rule needs both a catalog ID and a rule ID")
    }

    /// 🔑️ Resolves the owned rule ID or the ambient pair.
    pub fn identity(&self) -> Puzzle2dCompatibilityIdentity<'_> {
        Puzzle2dCompatibilityIdentity::from_parts(&self.source, &self.target, self.catalog_id.as_ref(), self.id.as_ref())
    }

    /// 🧱️ Reconstructs every persisted field from the mutation.
    pub fn record(&self) -> Puzzle2dKindCompatibility {
        Puzzle2dKindCompatibility {
            source: self.source.clone(),
            target: self.target.clone(),
            bidirectional: self.bidirectional,
            important: self.important,
            specificity: self.specificity,
            id: self.id.clone(),
            catalog_id: self.catalog_id.clone(),
        }
    }
}

/// 🏗️ Builds an edit that writes the complete authored compatibility rule.
pub fn connect_kind_compatibility<Op: From<ConnectKindCompatibility>>(row: Puzzle2dKindCompatibility, index: Option<usize>) -> Op {
    let Puzzle2dKindCompatibility { source, target, bidirectional, important, specificity, id, catalog_id } = row;
    Op::from(ConnectKindCompatibility { source, target, bidirectional, important, specificity, index, id, catalog_id })
}

impl<Op> protocol::MutationKind<Puzzle2dSnapshot, Op> for ConnectKindCompatibility
where
    Op: protocol::Mutation<Puzzle2dSnapshot, Diff = Puzzle2dDiff> + From<ConnectKindCompatibility> + From<DisconnectKindCompatibility>,
 {

    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor { verb: "connect", entity: "kind-compatibility", kind: "connect-kind-compatibility", record: "ConnectedKindCompatibility" };



    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Connect kind compatibility \"{}\" -> \"{}\"", self.source, self.target), &format!("Artkompatibilität \"{}\" -> \"{}\" herstellen", self.source, self.target))
    }
    fn target(&self) -> Vec<String> {
        vec![self.source.to_string_owner(), self.target.to_string_owner()]
    }

}
impl<Op> protocol::ColdMutationKind<Puzzle2dSnapshot, Op> for ConnectKindCompatibility
where
    Op: protocol::ColdMutation<Puzzle2dSnapshot, ReferenceDiff = Puzzle2dDiff> + From<ConnectKindCompatibility> + From<DisconnectKindCompatibility>,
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
