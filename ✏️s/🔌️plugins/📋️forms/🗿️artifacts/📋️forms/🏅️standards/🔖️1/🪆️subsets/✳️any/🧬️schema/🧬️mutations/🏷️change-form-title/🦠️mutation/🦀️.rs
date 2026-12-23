//! 🖋️ Forms mutation payload — `change-form-title`, the document-level `title` scalar's `change`
//! verb (a `None` clears it — `title` is optional, so `rename`'s always-a-new-name shape doesn't
//! fit). Physical dir name (`📖update-playbook`, wired by `🦀️.rs`) predates the semantic
//! rename; the Rust module is still `update_playbook`, the type/variant/kind are `change-form-title`.

use crate::{FormsDiff, FormsSnapshot};
use protocol::{MutationKind, SemanticDescriptor};

//#region 🖋️ChangeFormTitle
/// 🖋️ Sets the document's `title` scalar.
#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, dsl::MutationLeaf, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct ChangeFormTitle {
    pub new_title: Option<String>,
    /// 🔒️ The value an undo expects to still hold; a different one refuses the event instead of overwriting it.
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub expected: Option<crate::schema::diff::FormsOptionalText>,
}

impl<Op> MutationKind<FormsSnapshot, Op> for ChangeFormTitle
where
    Op: protocol::Mutation<FormsSnapshot, Diff = FormsDiff> + From<ChangeFormTitle>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "change", entity: "form-title", kind: "change-form-title", record: "ChangedFormTitle" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&{
        match &self.new_title {
            Some(title) => format!("Change form title to \"{title}\""),
            None => "Clear form title".to_string(),
        }
        }, &{
        match &self.new_title {
            Some(title) => format!("Formulartitel auf \"{title}\" ändern"),
            None => "Formulartitel leeren".to_string(),
        }
        })
    }
}

impl<Op> protocol::ColdMutationKind<FormsSnapshot, Op> for ChangeFormTitle
where
    Op: protocol::ColdMutation<FormsSnapshot, ReferenceDiff = FormsDiff> + From<ChangeFormTitle>,
{
    fn diff(&self, base: &FormsSnapshot) -> protocol::MutationOutcome<FormsDiff> {
        crate::standards::v1::subsets::any::schema::mutations::change_form_title::diff::diff_change_form_title(self, base)
    }
    fn inverse(&self, base: &FormsSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok({
        crate::standards::v1::subsets::any::schema::mutations::change_form_title::inverse::inverse_change_form_title(self, base)?
    
    })
}
}
//#endregion 🖋️ChangeFormTitle
