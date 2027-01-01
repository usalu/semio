//! 📋️ Drawing play app commands command — `copy-style`.

use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{layer_base, visit_selected_drawing_layers, DrawingLayerNode};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "copy-style")]
pub struct CopyStyle {}

pub(crate) fn style_source<'a>(document:&'a DrawingSnapshot,ids:&[String])->Option<&'a DrawingLayerNode> {
    let mut order=std::collections::BTreeMap::new();
    for (index,id) in ids.iter().enumerate() {order.entry(id.as_str()).or_insert(index);}
    let mut chosen:Option<(usize,&'a DrawingLayerNode)>=None;
    visit_selected_drawing_layers(document,ids,|layer,_| {
        let id=layer_base(layer).id.to_string_owner();
        if let Some(&index)=order.get(id.as_str()) {if chosen.is_none_or(|(best,_)|index<best) {chosen=Some((index,layer));}}
    });
    chosen.map(|(_,layer)|layer)
}

/// 📋️ Remembers the first selected layer's style in this window's ephemeral state; neither the document nor the system clipboard changes.
pub fn handle(_payload: &CopyStyle, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let layer = style_source(doc.snapshot, &session.interaction.ids).ok_or_else(|| Fault::from("drawing.style.copy-source"))?;
    session.window_transient.style_clipboard = semio_framework_pack_json::to_json_string(&crate::style_transfer::DrawingStyle::of(layer));
    Ok(Emit::effect(semio_plugin::Effect::Notify { message: session.labels.style_copied.as_str().to_owned() }))
}
