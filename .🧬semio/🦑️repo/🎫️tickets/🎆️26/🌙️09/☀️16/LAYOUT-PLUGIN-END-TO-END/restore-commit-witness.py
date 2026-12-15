import sys
F="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
def sub(t,a,b,n):
    c=t.count(a)
    if c!=n: sys.exit(f"expected {n} of {a[:80]!r}, found {c}")
    return t.replace(a,b)
s=open(F,encoding="utf-8").read()
s=sub(s,"pub async fn drive_original_typed_command(&mut self,tool_tag:&mut Option<ToolTag>,metadata:&mut Option<ActionMeta>,identity:","pub async fn drive_original_typed_command(&mut self,tool_tag:&mut Option<ToolTag>,metadata:&mut Option<ActionMeta>,commit_witness:bool,identity:",1)
s=sub(s,"dispatch.dispatch_typed_command_inner(self.original_typed_command,tool_tag,metadata,false,identity,cx)","dispatch.dispatch_typed_command_inner(self.original_typed_command,tool_tag,metadata,commit_witness,identity,cx)",1)
s=sub(s,"original_fault: &mut Option<Fault>, meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {","original_fault: &mut Option<Fault>, commit_witness:bool, meta: &mut Option<ActionMeta>, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>, cx:&mut semio_framework_job::StepContext<'_>) -> Result<Option<InvocationResult>, semio_framework_job::OriginalTurnFailure> {",1)
s=sub(s,"self.dispatch_action_received(action,&mut source,meta,identity,cx)","self.dispatch_action_received(action,&mut source,commit_witness,meta,identity,cx)",1)
s=sub(s,"async fn dispatch_action_received(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,source_meta:","async fn dispatch_action_received(&mut self,action:&str,source:&mut semio_plugin_instance_stores::action_ingress::ActionIngressSource,commit_witness:bool,source_meta:",1)
a,b=s.split("pub async fn dispatch_command(",1)
r,rest=b.split("\n    }\n",1) if False else (None,None)
i=s.index("async fn dispatch_action_received(");j=s.index("pub async fn dispatch_command(")
mid=s[i:j].replace("self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,identity,cx)","self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,identity,cx)")
s=s[:i]+mid+s[j:]
s=s.replace("self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,identity,cx)","self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,false,identity,cx)")
open(F,"w",encoding="utf-8").write(s)
p=open(P,encoding="utf-8").read()
p=sub(p,"self.command_ctx().dispatch_action(action, args, &mut None, meta, identity, cx)","self.command_ctx().dispatch_action(action, args, &mut None, false, meta, identity, cx)",1)
open(P,"w",encoding="utf-8").write(p)
print("ok")
