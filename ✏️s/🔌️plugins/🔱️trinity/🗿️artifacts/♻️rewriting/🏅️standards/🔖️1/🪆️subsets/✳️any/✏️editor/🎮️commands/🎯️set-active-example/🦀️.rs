//! 🎯️ Trinity Rewriting app command — `set-active-example`: loads a shipped example as the whole document.

use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use semio_plugin::{Emit, NoConfigMutation};

/// 🧬️ A whole-document swap, so it routes through `Effect::LoadDocument`; an unknown id changes nothing.
pub fn set_active_example(example_id: &str) -> Emit<RewriteRuleMutation, NoConfigMutation> {
    match crate::editor::rewriting::examples::document(example_id) {
        Some(next) => Emit { effects: vec![crate::editor::rewriting::document::reset_document_effect(&next)], ..Default::default() },
        None => Emit::default(),
    }
}
