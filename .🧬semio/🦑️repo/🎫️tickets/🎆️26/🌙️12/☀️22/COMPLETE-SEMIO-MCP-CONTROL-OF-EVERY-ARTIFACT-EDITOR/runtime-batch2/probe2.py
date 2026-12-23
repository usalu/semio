p='/Users/ueli/Documents/semio/.cache/native-mcp/src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖥️host/🔀️post-turn-relay/🎟️unit/🦀️.rs'
s=open(p,encoding='utf8').read()
old='fn original_unit_flow_retains_donor_before_instance_birth_and_retires_after_cancel(){'
new=old+'eprintln!("PROBE sizes failure={} progress={} flow={}",std::mem::size_of::<semio_framework_job::OriginalTurnFailure>(),std::mem::size_of::<semio_plugin_host_guest_runtime::OwnedOriginalCallProgress>(),std::mem::size_of::<crate::original_unit_flow::GuestRelayUnitFlow>());'
import sys
if sys.argv[1:]==['revert']: s=s.replace(new,old)
elif new not in s: s=s.replace(old,new)
open(p,'w',encoding='utf8').write(s)
