//! 🎯️ Trinity Rewriting app command — `set-active-example`: loads a shipped example as the whole document.

use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation};

/// 🧬️ A whole-document swap, so it routes through `Effect::LoadDocument`; an example that cannot be loaded is refused with its reason.
pub fn set_active_example(example_id: &str) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let next = crate::editor::rewriting::examples::document(example_id).map_err(|reason| Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.example-refused"), reason))?;
    Ok(Emit { effects: vec![crate::editor::rewriting::document::reset_document_effect(&next)], ..Default::default() })
}
