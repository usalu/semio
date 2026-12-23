//! 🖼️ The geometry a converged evaluation owes the preview: which meshes stay resident and which handles the kernel still has to tessellate.

use semio_framework_value::{RetainedAllocationEffect,ValueError};
use semio_os_flow_preview::{pending_preview_handles,preview_retention_handles,preview_tessellate_requests,preview_viewport_items_for_widget,retain_preview_meshes,PreviewEvaluationSource};
use semio_plugin::ExtensionInvocation;

/// 🪚️ Retains every mesh the evaluation still shows and returns the tessellations it is missing; the window then awaits exactly those answers.
pub fn preview_geometry_requests(session:&mut flow::FlowEvalSession,window_id:&str,window_kind_id:&str,tolerance:f64,effect:&mut RetainedAllocationEffect<'_>)->Result<Vec<ExtensionInvocation>,ValueError>{
 session.note_preview_tessellate_tolerance(tolerance);
 let text=PreviewEvaluationSource::WithFallback.text(session);if text.is_empty(){return Ok(Vec::new())}
 let eval=semio_framework_pack_json::parse(text,semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap_or_else(|_|semio_framework_pack_json::Value::Object(semio_framework_pack_json::Object::new()));
 let widgets:Vec<&str>=eval.as_object().into_iter().flat_map(|object|object.iter().map(|(widget,_)|widget)).collect();
 let live=preview_retention_handles(&eval,widgets.iter().copied(),session);
 let handles:Vec<String>=widgets.iter().flat_map(|widget|preview_viewport_items_for_widget(&eval,widget)).map(|item|item.handle).collect();
 let pending=pending_preview_handles(session,handles,tolerance);
 retain_preview_meshes(session,live,effect)?;
 Ok(preview_tessellate_requests(window_id,window_kind_id,session,pending,tolerance))
}
