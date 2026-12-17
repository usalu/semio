//! 🧬️ Footprint draft mutation aggregate.

use super::*;
#[path = "✏️set-footprint-draft/🦀️.rs"]
mod set_draft;
pub(crate) use set_draft::SetFootprintDraft;

#[derive(Clone, Debug, PartialEq, DslEnum, ToValue, FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = DraftWindow, diff = DraftDiff, schema = "fem.solidfootprintdraft", reference = DraftWindow, reference_diff = DraftDiff)]
pub(crate) enum DraftMutation {
    #[dsl(key = "set-footprint-draft")]
    SetFootprintDraft(SetFootprintDraft),
}

