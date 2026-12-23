"""🪚️ Re-applies the MCP plugin-runtime split to existing tracked files. Run from the repo root. Every edit is anchored and idempotent."""
import re
MC='🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/'
FW='🛍️products/💻️os/🔨️modules/🌉️mcp/'
W=MC+'🏠️workspace/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/'
CH=W+'📨️plugin-artifact-channel/'
pending={}
def read(p):
    return pending[p] if p in pending else open(p,encoding='utf-8').read()
def sub(p,old,new,done,count=1):
    s=read(p)
    if done(s): return
    n=s.count(old)
    assert n>=1 and (count==0 or n==count),(p,old[:90],n)
    pending[p]=s.replace(old,new)
NW='#[cfg(not(target_arch = "wasm32"))]\n'
codec=W+'🗂️guest-document-codec/🦀️.rs'
s=read(codec)
if 'extern crate semio_os_kernel' not in s:
    a=s.index("/// 🌐️ The process's document-socket I/O reactor"); b=s.index("/// 🗂️ One package's own document codec")
    hub=read(W+'🤖️hub-agent-session/🦀️.rs')
    assert s[a:b].rstrip() in hub, 'presence helpers changed since they were moved'
    pending[codec]=s[:a]+s[b:]
sub(codec,"/// ⛽️ The ceiling one pure `codec` call runs under. The WIT states the contract these functions [Design notes](README.md#source-notes-18).\n"+NW+"pub(crate) const DOCUMENT_BACKBONE_BINDING_GENERATION: u64 = 1;\n\n",'',lambda s:'DOCUMENT_BACKBONE_BINDING_GENERATION' not in s)
head='//! 🗂️ Guest document codec routes: print, apply, replay, compile and sqlite snapshot bridges.\n'
sub(codec,head,head+'\n'+NW+'extern crate semio_os_kernel as store;\n\n#[cfg(test)]\nuse semio_framework_value_testing_allocator as _;\n\n#[cfg(all(test, not(target_arch = "wasm32")))]\n#[path = "../🪶️sqlite/🧪️tests/guest-input-slot.rs"]\nmod guest_sqlite_original;\n',lambda s:'extern crate semio_os_kernel' in s)
sub(codec,'use crate::compiled_components::shared_plugin_runtime;\n','use semio_os_mcp_compiled_components::{shared_compiled_component, shared_plugin_runtime};\n',lambda s:'use semio_os_mcp_compiled_components::' in s)
sub(codec,NW+'use crate::plugin_artifact_channel::shared_compiled_component;\n','',lambda s:'use crate::plugin_artifact_channel' not in s)
sub(codec,'crate::compiled_components::activation_fault','semio_os_mcp_compiled_components::activation_fault',lambda s:'crate::compiled_components::' not in s,0)
sub(W+'🪶️sqlite/🧪️tests/guest-input-slot.rs','../../../🏠️workspace/🪶️sqlite/','../../../🪶️sqlite/',lambda s:'../../../🏠️workspace/' not in s,0)
sub(CH+'🦀️.rs',NW+'use crate::guest_document_codec::DOCUMENT_BACKBONE_BINDING_GENERATION;\n','',lambda s:'DOCUMENT_BACKBONE_BINDING_GENERATION' not in s)
sub(CH+'🦀️.rs',NW+'#[path = "📖️folder-pair/🦀️.rs"]\npub mod folder_pair;\n\n','',lambda s:'mod folder_pair' not in s)
sub(CH+'🦀️.rs','{ComponentBytes, scoped_compiled_component, shared_plugin_runtime};','{ComponentBytes, scoped_compiled_component, shared_compiled_component, shared_plugin_runtime};',lambda s:'shared_compiled_component' in s)
sub(CH+'📂️documents-and-backbone/🦀️.rs','//#region 🔖️ArtifactChannel\n','/// 🔢️ The generation of the document backbone binding every session document load names.\n'+NW+'const DOCUMENT_BACKBONE_BINDING_GENERATION: u64 = 1;\n\n//#region 🔖️ArtifactChannel\n',lambda s:'const DOCUMENT_BACKBONE_BINDING_GENERATION' in s)
sub(CH+'💰️budgets-and-limits/🦀️.rs','\n'+NW+'pub(crate) fn shared_compiled_component(runtime: &GuestRuntimes, plugin_id: &str, bytes: &[u8]) -> Result<semio_plugin_host::CompiledHandle, GatewayError> {\n    scoped_compiled_component(runtime, plugin_id, ComponentBytes::Held(bytes), &ActivationScope::detached())\n}\n','',lambda s:'fn shared_compiled_component' not in s)
cc=W+'🧊️compiled-components/🦀️.rs'
sub(cc,'/// 🔎️ Isolated compile workers alive right now','/// 🧩️ The compiled code of the held component `bytes` of `plugin_id`, outside any cancellable activation.\n'+NW+'pub fn shared_compiled_component(runtime: &GuestRuntimes, plugin_id: &str, bytes: &[u8]) -> Result<semio_plugin_host::CompiledHandle, GatewayError> {\n    scoped_compiled_component(runtime, plugin_id, ComponentBytes::Held(bytes), &ActivationScope::detached())\n}\n\n/// 🔎️ Isolated compile workers alive right now',lambda s:'fn shared_compiled_component' in s)
fp=CH+'📖️folder-pair/'
s=read(fp+'🦀️.rs')
if 'extern crate' not in s:
    lines=s.split('\n'); i=next(k for k,l in enumerate(lines) if not l.startswith('//!'))
    lines[i:i]=['','#![cfg(not(target_arch = "wasm32"))]','','extern crate semio_os_kernel as store;']
    pending[fp+'🦀️.rs']='\n'.join(lines)
h=fp+'📜️history/🦀️.rs'
sub(h,'use semio_os_mcp_port::channel_port::HostOperationPolicy;\n','',lambda s:'use semio_os_mcp_port' not in s)
sub(h,'{GuestRelayDriverPolicy, GuestRelayWakeDriver};','{GuestRelayOperationCaps, GuestRelayOperationRequest, GuestRelayWakeDriver};',lambda s:'GuestRelayOperationCaps' in s)
sub(h,'from one persisted Pack and SPR pair with request cancellation and paid close.',"from one persisted Pack and SPR pair under the caller's operation caps and request, with cancellation and paid close.",lambda s:"under the caller's operation caps" in s)
sub(h,'    host: GuestRelayDriverPolicy, policy: HostOperationPolicy, cancelled: fn() -> bool,','    mut caps: GuestRelayOperationCaps, mut request: GuestRelayOperationRequest, cancelled: fn() -> bool,',lambda s:'mut caps: GuestRelayOperationCaps' in s)
sub(h,'    let mut caps = super::super::channel_record::operation_caps(host, policy);\n    let mut request = super::super::budgets_and_limits::implicit_editor_request(caps.maximum_lifetime_microseconds);\n','',lambda s:'super::super::' not in s)
rt=MC+'⚙️plugin-runtime/🦀️.rs'
sub(rt,'#[path = "../🏠️workspace/🗂️guest-document-codec/🦀️.rs"]\npub mod guest_document_codec;\n\n#[cfg(test)]\n#[path = "../🏠️workspace/🪶️sqlite/🧪️tests/guest-input-slot.rs"]\npub mod guest_document_codec_guest_sqlite_original;\n','pub use semio_os_mcp_guest_document_codec as guest_document_codec;\n\n#[path = "../🏠️workspace/🤖️hub-agent-session/🦀️.rs"]\npub mod hub_agent_session;\n',lambda s:'hub_agent_session' in s)
sub(W+'🛂️gateway-backend/🦀️.rs','use semio_os_mcp_plugin_runtime::guest_document_codec::{agent_presence_moment, agent_presence_peer, hub_socket_reactor, register_guest_document_codec};','use semio_os_mcp_plugin_runtime::guest_document_codec::register_guest_document_codec;\n'+NW+'use semio_os_mcp_plugin_runtime::hub_agent_session::{agent_presence_moment, agent_presence_peer, hub_socket_reactor};',lambda s:'hub_agent_session' in s)
sub(W+'🧪️tests/🔬️quick/🦀️.rs','use semio_os_mcp_plugin_runtime::guest_document_codec::{agent_presence_moment, agent_presence_peer, guest_apply_ops_binary,','use semio_os_mcp_plugin_runtime::hub_agent_session::{agent_presence_moment, agent_presence_peer};\nuse semio_os_mcp_plugin_runtime::guest_document_codec::{guest_apply_ops_binary,',lambda s:'hub_agent_session' in s)
for path,pre in [('Cargo.toml','🧰️framework/'+FW),('🧰️framework/Cargo.toml',FW)]:
    old=f'    "{pre}🏠️workspace/🧊️compiled-components/📦️packages/🦀️rust",\n'
    sub(path,old,old+f'    "{pre}🏠️workspace/🗂️guest-document-codec/📦️packages/🦀️rust",\n    "{pre}🏠️workspace/📨️plugin-artifact-channel/📖️folder-pair/📦️packages/🦀️rust",\n',lambda s:'🗂️guest-document-codec/📦️packages' in s)
rm=MC+'⚙️plugin-runtime/📦️packages/🦀️rust/Cargo.toml'
drop={'framework_hash','semio-framework-schema-registry','semio-framework-dsl-record','semio-framework-job-native-decode','semio-framework-replication','semio-framework-value-native-owned','semio-os-history','semio-os-store-document','semio-plugin-document-media','semio-framework-test-fixtures','semio-framework-trace-memory-testing','semio-framework-value-testing-admission'}
s=read(rm)
s2='\n'.join(l for l in s.split('\n') if l.split('=')[0].strip() not in drop)
if 'semio-os-mcp-guest-document-codec' not in s2:
    anchor='semio-framework = { workspace = true }'
    assert s2.count(anchor)==1
    s2=s2.replace(anchor,'semio-os-mcp-guest-document-codec = { path = "../../../🏠️workspace/🗂️guest-document-codec/📦️packages/🦀️rust" }\n'+anchor)
if s2!=s: pending[rm]=s2
def block_after(p,name,new,count):
    s=read(p)
    if new in s: return
    pat=re.compile(r'( +)\{\n +"package": "semio-os-mcp-compiled-components",\n +"optLevel": "3"\n +\},\n')
    t,n=pat.subn(lambda m:m.group(0)+m.group(0).replace(name,new),s); assert n==count,(p,n); pending[p]=t
block_after(L+'🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json','semio-os-mcp-compiled-components','semio-os-mcp-guest-document-codec',3)
s=read('📋️build-owners.json')
if 'semio-os-mcp-folder-pair' not in s:
    i=s.index('"name": "semio-os-mcp-compiled-components"'); a=s.rindex('    {\n',0,i); b=s.index('    },\n',i)+7
    block=s[a:b]
    mk=lambda n,r:block.replace('semio-os-mcp-compiled-components',n).replace(W+'🧊️compiled-components',W+r)
    pending['📋️build-owners.json']=s[:b]+mk('semio-os-mcp-folder-pair','📨️plugin-artifact-channel/📖️folder-pair')+mk('semio-os-mcp-guest-document-codec','🗂️guest-document-codec')+s[b:]
for p in [L+'🔣️taxonomy.json',L+'🧪️tests/🧫️fixtures/🌳️transaction-taxonomy-snapshot/🔣️.json']:
    s=read(p)
    if 'hub-agent-session' not in s:
        pat=re.compile(r'( +)"🗂️guest-document-codec",\n'); assert len(pat.findall(s))==1
        pending[p]=pat.sub(lambda m:m.group(0)+m.group(1)+'"🤖️hub-agent-session",\n',s)
for p,t in pending.items():
    open(p,'w',encoding='utf-8').write(t)
print('rewrote',len(pending),'files')
