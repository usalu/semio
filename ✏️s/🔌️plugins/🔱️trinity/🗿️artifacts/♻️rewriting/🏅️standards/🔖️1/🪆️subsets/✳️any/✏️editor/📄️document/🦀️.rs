//! 📄️ Rewriting editor document helpers: the default and reset document and the working graph's manifest.

use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::standards::v1::subsets::any::schema::model::REWRITE_RULE_SCHEMA;
use store::snapshot::ArtifactPack;

pub use crate::standards::v1::subsets::any::content::empty_rule_state as default_rule_state;

/// 🧬️ Whole-document replace is banned from the `Mutation` enum, so `resetRule` builds an `Effect::LoadDocument`
/// (outside undo history) instead of an `artifact_mutations` entry.
pub fn reset_document_effect(state: &RewritingSnapshot) -> semio_plugin::Effect {
    let pack = <RewritingSnapshot as ArtifactPack>::encode_pack(state);
    let spr = ::semio_framework_async::poll::resolve_ready(store::os_store::text_format::empty_document_spr("rewriting", REWRITE_RULE_SCHEMA));
    semio_plugin::Effect::LoadDocument { pack, spr }
}

/// 🧾️ The working graph's interned manifest named by its `manifestId`; `None` when the id resolves to none.
pub fn resolved_working_manifest(state: &RewritingSnapshot) -> Option<std::sync::Arc<semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::manifest::Manifest>> {
    state.working_graph.manifest().ok()
}
