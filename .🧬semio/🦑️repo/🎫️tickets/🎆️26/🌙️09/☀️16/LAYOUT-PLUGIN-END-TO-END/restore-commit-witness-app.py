import sys
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs"
F="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧷️command-routes/📥️staging/🚦️actions/🦀️.rs"
L=".cache/f/lost/1797246173751-000000-g1-server/"+P
def sub(t,a,b,n=1):
    c=t.count(a)
    if c!=n: sys.exit(f"expected {n} of {a[:90]!r}, found {c}")
    return t.replace(a,b)
lost=open(L,encoding="utf-8").read()
i=lost.index("    fn enqueue_witness_ack_request(");j=lost.index("    async fn handle_action_invocation(")
block=lost[i:j]
p=open(P,encoding="utf-8").read()
if "fn take_typed_operation_composed_result_for" not in p:
    k=p.index("    async fn handle_action_invocation(")
    p=p[:k]+block+p[k:]
p=sub(p,"original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, meta: &mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>,OriginalTurnFailure> {","original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, commit_witness:bool, meta: &mut Option<ActionMeta>, identity: &mut EntityIdentityAuthority<'_>, cx:&mut StepContext<'_>) -> Result<Option<InvocationResult>,OriginalTurnFailure> {",2)
p=sub(p,"self.members_ctx().handle_action_invocation(address, source_args, original_fault, active_mode_id, meta, identity, cx)","self.members_ctx().handle_action_invocation(address, source_args, original_fault, active_mode_id, commit_witness, meta, identity, cx)")
p=sub(p,"self.command_ctx().dispatch_command(address, source_args, original_fault, active_mode_id, meta, identity, cx)","self.command_ctx().dispatch_command(address, source_args, original_fault, active_mode_id, commit_witness, meta, identity, cx)")
open(P,"w",encoding="utf-8").write(p)
s=open(F,encoding="utf-8").read()
s=sub(s,"original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, source_meta: &mut Option<ActionMeta>,","original_fault: &mut Option<Fault>, active_mode_id: Option<&str>, commit_witness:bool, source_meta: &mut Option<ActionMeta>,")
g='''        let command_id=address.command_id.as_str();
        if shell_owned_verb(command_id)'''
s=sub(s,g,'''        let command_id=address.command_id.as_str();
        if commit_witness && (!matches!(&address.owner, ManifestCommandOwnerAddress::App { .. }) || matches!(command_id, "undo" | "redo" | "copy" | "cut" | "paste") || A::original_host_configuration(command_id).is_some()) {
            return Err(plugin_sdk_fault("commit witness requires an original app-owned typed command").into());
        }
        if shell_owned_verb(command_id)''')
i=s.index("pub async fn dispatch_command(");j=s.index("\n    pub ",i+10) if "\n    pub " in s[i+10:] else len(s)
k=s.index("pub async fn dispatch_command_frame(") if "pub async fn dispatch_command_frame(" in s else len(s)
seg=s[i:k].replace("self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,false,identity,cx)","self.drive_original_typed_command(&mut source.original_tool_tag,source_meta,commit_witness,identity,cx)")
s=s[:i]+seg+s[k:]
open(F,"w",encoding="utf-8").write(s)
print("ok", s.count("source_meta,commit_witness,identity"), s.count("source_meta,false,identity"))
