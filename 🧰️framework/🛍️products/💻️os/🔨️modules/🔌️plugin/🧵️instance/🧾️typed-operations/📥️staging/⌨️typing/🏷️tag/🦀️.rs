//! 🏷️ Adapts the mounted app and its retained slots to paid tag capture.
use semio_plugin_decl_app::ArtifactApp;
use semio_plugin_decl_emission::ActionMeta;
use semio_plugin_instance_extension::InstanceExtension;
use semio_plugin_tool_machine::ToolTag;
use semio_framework_value::DslValue;
use semio_framework_job::{StepContext,OriginalTurnFailure};
use crate::typed_bundle::TypedCtx;
use store::{ReferenceSpaceMember,MemberFactory};
impl<A:ArtifactApp,M:ReferenceSpaceMember+MemberFactory+'static,X:InstanceExtension> TypedCtx<'_,A,M,X>{
 /// 🪢️ Resolves the mounted app only when a tag source was selected.
 pub async fn capture_original_tool_tag(&mut self,action:&str,args:Option<&DslValue>,meta:&ActionMeta,cx:&mut StepContext<'_>,output:&mut Option<ToolTag>,ready:&mut bool,typing:&mut semio_plugin_instance_original_typing::OriginalTypingDispatch<A>)->Result<bool,OriginalTurnFailure>{
  let app=if !*ready&&semio_plugin_tool_machine::original_tool_tag_selection(args).is_some(){Some(self.app.instance_id().await)}else{None};
  semio_plugin_instance_original_typing::capture_original_tool_tag(app,action,args,meta,cx,output,ready,typing,&mut self.tools.original_tool_tag_capture,&mut self.tool_machines.admissions.tag)
 }
}
