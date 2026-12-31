//! 🌳️ Page the accessible outline of one addressed BIM window.

use super::*;

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "bim-outline-page")]
pub struct BimOutlinePage {
    pub offset: u64,
    pub anchor: String,
}

pub fn handle(payload: &BimOutlinePage, _doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if payload.anchor.is_empty() || payload.anchor.len() > 1024 || payload.offset > 9_007_199_254_740_991 || !ctx.view.as_ref().is_some_and(|view| view.window_id.is_some()) {
        return Err(Fault::from("bim-outline-page-invalid"));
    }
    let mut next = ctx.window_transient.clone();
    next.outline_generation = next.outline_generation.checked_add(1).ok_or_else(|| Fault::from("bim-outline-page-generation"))?;
    next.outline_anchor.clone_from(&payload.anchor);
    next.outline_offset = payload.offset;
    ctx.transient_out = Some(next);
    Ok(Emit::default())
}
