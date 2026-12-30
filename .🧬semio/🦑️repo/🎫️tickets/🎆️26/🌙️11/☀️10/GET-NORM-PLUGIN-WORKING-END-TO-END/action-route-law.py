import pathlib
r=pathlib.Path.cwd()/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
def compact(path): return "".join((r/path).read_text().split())
a=compact("⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs")
b=compact("⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs")
t=compact("🧪️tests/🔬️plugin-runtime-dff-public-action-admission/🦀️.rs")
for x in ["receiving.advance_step(cx)","receiving.advance_surface_refresh(runtime,instance_id,cx)","with_instances_turn_mut(runtime,|list|", "find_instance(list,instance_id)?", "drive_self_waking_ready(instance.app.handle_action_invocation("]:
 assert x in a,x
for x in ["owner.advance_manifest_step(","protocol::AppCommand::Command{..}=>unreachable!"]:
 assert x in b,x
for x in ["receiving.advance_step(cx)","owner.advance_manifest_step(","find_instance(list,instance_id)?", "drive_self_waking_ready(instance.app.handle_action_invocation("]:
 assert x in t,x
print("typed action route source law passed")
