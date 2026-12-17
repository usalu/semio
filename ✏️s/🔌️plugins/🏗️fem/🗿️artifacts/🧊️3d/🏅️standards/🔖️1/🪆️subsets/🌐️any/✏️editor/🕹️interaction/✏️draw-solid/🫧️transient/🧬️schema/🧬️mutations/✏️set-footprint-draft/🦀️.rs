//! ✏️ Replaces the addressed footprint draft.

use super::*;

#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-footprint-draft")]
#[mutation_leaf(contract = ::protocol)]
pub(crate) struct SetFootprintDraft {
    #[dsl(block)]
    pub(crate) window: DraftWindow,
}

impl protocol::MutationKind<DraftWindow, DraftMutation> for SetFootprintDraft {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {
        verb: "set", entity: "solid-footprint-draft", kind: "set-footprint-draft", record: "SetFootprintDraft",
    };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Update Solid Footprint Draft", "Entwurf des Volumenkörperumrisses bearbeiten")
    }
    fn target(&self) -> Vec<String> { vec!["footprint".into()] }
}

impl protocol::ColdMutationKind<DraftWindow, DraftMutation> for SetFootprintDraft {
    fn diff(&self, base: &DraftWindow) -> protocol::MutationOutcome<DraftDiff> {
        if base == &self.window { return protocol::MutationOutcome::empty(); }
        protocol::MutationOutcome::new(DraftDiff { replacement: Some(self.window.clone()) })
    }
    fn inverse(&self, base: &DraftWindow) -> Result<Vec<DraftMutation>, semio_framework_value::ValueError> {
        Ok(vec![Self { window: base.clone() }.into()])
    }
}

