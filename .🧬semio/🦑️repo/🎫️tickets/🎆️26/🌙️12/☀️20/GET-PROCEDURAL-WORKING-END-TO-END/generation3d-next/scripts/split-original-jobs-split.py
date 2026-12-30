import os,re
B='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/〰️analytic-curves'
L=B+'/🪜️stages'
def read(p): return open(p,encoding='utf-8').read()
def write(p,t):
    os.makedirs(os.path.dirname(p),exist_ok=True)
    open(p,'w',encoding='utf-8').write(t)
def sub(t,old,new,count=1):
    assert t.count(old)==count,(old,t.count(old))
    return t.replace(old,new)
def publish(t,names):
    for n in names:
        t,c=re.subn(r'^([ \t]*)(?:pub\(super\) )?((?:const )?(?:fn|struct|enum) '+n+r')\b',r'\1pub \2',t,flags=re.M)
        assert c>=1,n
    return t
root=read(B+'/🦀️.rs')

a=root.index('enum QueryOutput {')
b=root.index('impl GeometryOutput {')
fields=root[a:b]
root=root[:a]+root[b:]
fields=sub(fields,'enum QueryOutput {','/// 💬️ The value of a geometry query, published field by field as a typed dictionary.\npub enum QueryOutput {')
fields=sub(fields,"    fn label(mut label: u64)","    pub fn label(mut label: u64)")
fields=sub(fields,"    fn field(&self, channel","    pub fn field(&self, channel")
fields=sub(fields,"#[derive(Clone, Copy)]\nenum Field<'a> {","#[derive(Clone, Copy)]\n/// 🧩️ One entry of a published result dictionary.\npub enum Field<'a> {")
fields=sub(fields,"    fn text(self)","    pub fn text(self)")

a=root.index('fn text_demand(')
b=root.index('impl OperatorJob for OriginalGeometryJob')
chunks=[];cur=[]
for line in root[a:b].split('\n'):
    if not cur and not line.strip(): continue
    cur.append(line)
    if line=='}' or (re.match(r'fn ',line) and line.endswith('}')):
        chunks.append('\n'.join(cur));cur=[]
assert not ''.join(cur).strip(),cur
def name(c): return re.search(r'^fn (\w+)',c,re.M)[1]
chunks={name(c):c for c in chunks}
base=['text_demand','item','write_text']
inputs=['geometry_handle','exchange_text','geometry_atom_handle','geometry_handle_value','loft_profiles','shell_open_faces','dictionary_depth','number','point','invalid_point_list','point_list','invalid_boundary_list','nested_boundary_list','boundary_point_list','list_key','spline_number','listed_point','defeature_source','invalid_sew_input','sew_faces','sew_face','compound_members','compound_member']
keep=[c for n,c in chunks.items() if n not in base+inputs]
print('kept',[n for n in chunks if n not in base+inputs])
root=root[:a]+'\n\n'.join(keep)+'\n\n'+root[b:]

def pubfn(c): return re.sub(r'^fn ',"pub fn ",c,count=1,flags=re.M)
docs={
'text_demand':'/// 🎟️ Quotes the next turn of [`write_text`].\n',
'item':'/// ☝️ The receipt of one processed item.\n',
'write_text':'/// ✍️ Reserves, then copies `source` into `target` within one grant.\n',
'geometry_handle':'/// 🔑️ The canonical geometry handle of one input port.\n',
'exchange_text':'/// 📄️ The text document of an import request.\n',
'geometry_atom_handle':'/// 🪪️ The canonical handle of one geometry value.\n',
'geometry_handle_value':'/// 🔎️ The handle text of one geometry value, if it has one.\n',
'loft_profiles':'/// 🪆️ The two Loft profiles in list order.\n',
'shell_open_faces':'/// 🕳️ The optional list of faces a shell leaves open.\n',
'dictionary_depth':'/// 📏️ The traversal depth a dictionary lookup needs.\n',
'number':'/// 🔢️ One finite numeric input component.\n',
'point':'/// 📍️ One input point.\n',
'invalid_point_list':'/// 🚫️ The refusal of a malformed point list.\n',
'point_list':'/// 🧵️ The ordered point list of the input.\n',
'invalid_boundary_list':'/// ⛔️ The refusal of malformed Coons boundaries.\n',
'nested_boundary_list':'/// 🪟️ The four Coons boundary lists.\n',
'boundary_point_list':'/// 🧶️ One Coons boundary point list.\n',
'list_key':'/// 🗝️ The decimal dictionary key of a list index.\n',
'listed_point':'/// 📌️ The point at one index of a list.\n',
'defeature_source':'/// 🩹️ The shape, selected faces, count and input depth of a defeature request.\n',
'invalid_sew_input':'/// 🙅️ The refusal of a malformed sewing request.\n',
'sew_faces':'/// 🧷️ The face list of a sewing request.\n',
'sew_face':'/// 🪡️ One face handle of a sewing request.\n',
'compound_members':'/// 🧺️ The solid list of a compound request.\n',
'compound_member':'/// 🧱️ One solid handle of a compound request.\n',
}
def item(n):
    c=chunks[n]
    return (docs[n] if not c.startswith('///') else '')+pubfn(c)
inputs_rs='''//! 🔎️ Borrowed reads of an operator's original input dictionary.

use neural_engine::{Atom, Dictionary, Value};
use semio_framework_3d_brep_engine::Brep;
use semio_framework_value::{ValueError, ValueRefusalKind};

'''+'\n\n'.join(item(n) for n in inputs)+'\n'
write(L+'/🔎️inputs/🦀️.rs',inputs_rs)

write(L+'/🏷️fields/🦀️.rs','//! 🏷️ The typed field stream of a published result.\n\n'+fields.rstrip()+'\n')

lib='''//! 🪜️ The self-contained stages of the original geometry job: input reads, result fields and the stepped sub-jobs
//! that need no knowledge of the operator selection.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError, ValueRefusalKind};

#[path = "🔎️inputs/🦀️.rs"]
pub mod inputs;
#[path = "🏷️fields/🦀️.rs"]
pub mod fields;
#[path = "🧾️topology-output/🦀️.rs"]
pub mod topology_output;
#[path = "🧊️deconstruct/🦀️.rs"]
pub mod deconstruct;
#[path = "🧭️distance-search/🦀️.rs"]
pub mod distance_search;
#[path = "🧱️step-group/🦀️.rs"]
pub mod step_group;
#[path = "🎯️hit-points/🦀️.rs"]
pub mod hit_points;
#[path = "🔪️compound-cut/🦀️.rs"]
pub mod compound_cut;

'''+'\n\n'.join(item(n) for n in base)+'\n'
write(L+'/🦀️.rs',lib)

def move(d,edit):
    src=B+'/'+d+'/🦀️.rs'
    write(L+'/'+d+'/🦀️.rs',edit(read(src)))
    os.remove(src)

V='use semio_framework_value::'
def topology(t):
    t=sub(t,'''use super::*;
use super::deconstruct::LabelSelection;
''','''use std::mem::{size_of, take};

use neural_engine::{Atom, BudgetedOwnedEntry, Dictionary, Value};
'''+V+'''{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetainedWorkPoll, RetirementDemand, ValueError};
'''+V+'''retained_clone::retained_clone_grant_admits;
use semio_s_spatial_kernel_semio_session::Session;

use super::deconstruct::LabelSelection;
use super::{item, text_demand, write_text};
''')
    t=sub(t,'pub(super) struct TopologyOutput','/// 🐚️ One stepped topology list and its aliases.\npub struct TopologyOutput')
    t=sub(t,'pub(super) fn reached(','pub(crate) fn reached(')
    t=sub(t,'pub(super) fn reset(','pub(crate) fn reset(')
    return t.replace('pub(super) fn','pub fn')
move('🧾️topology-output',topology)
def deconstruct(t):
    t=sub(t,'''use super::*;
use super::topology_output::TopologyOutput;
''','''use std::mem::take;

use neural_engine::{Atom, BudgetedOwnedEntry, Dictionary, Value};
'''+V+'''{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetainedWorkPoll, RetirementDemand, ValueError, ValueRefusalKind};
'''+V+'''retained_clone::retained_clone_grant_admits;
''')
    t=sub(t,'use semio_s_spatial_kernel_semio_session::{NativeTopologyReach, ReachedTopology};','''use semio_s_spatial_kernel_semio_session::{NativeTopologyReach, ReachedTopology, Session};

use super::inputs::{dictionary_depth, geometry_atom_handle, geometry_handle};
use super::topology_output::TopologyOutput;
use super::{item, text_demand, write_text};''')
    t=sub(t,'pub(super) struct DeconstructOutput','/// 🧊️ The stepped deconstruction of one source geometry.\npub struct DeconstructOutput')
    return t.replace('pub(super) fn','pub fn')
move('🧊️deconstruct',deconstruct)
def labels(t):
    return sub(t,'''use super::*;
use semio_framework_3d_brep_engine::TopologyAlias;
use semio_framework_replication_history_index::HistoryFoldIndex;
''','''use std::mem::{size_of, take};

use neural_engine::Dictionary;
use semio_framework_3d_brep_engine::TopologyAlias;
use semio_framework_replication_history_index::HistoryFoldIndex;
'''+V+'''{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError};
use semio_s_spatial_kernel_semio_session::{NativeTopologyReach, ReachedTopology, Session};

use super::invalid;
use crate::inputs::dictionary_depth;
use crate::item;
''')
move('🧊️deconstruct/🎯️labels',labels)
def distance(t):
    t=sub(t,'use super::geometry_handle;','use super::inputs::geometry_handle;')
    return t.replace('pub(super) fn','pub fn')
move('🧭️distance-search',distance)
def step_group(t):
    t=sub(t,'use super::*;\n','''use std::mem::size_of;

use semio_framework_3d_brep_engine::{SolidGroupPublication, SolidPublication};
'''+V+'''{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError};
'''+V+'''retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_step_geometry::geometry::{StepSolid, StepSolidDecode};
use semio_s_spatial_kernel_semio_session::Session;

use super::item;
''')
    for n,d in (('plan_solid','/// 🧱️ Plans the publication of one certified STEP solid.\n'),('demand','/// 🎟️ Quotes the next group turn.\n'),('step','/// ⏱️ Advances one member, or plans the next one.\n'),('release_bytes','/// ♻️ The bytes a closed group and its decoder release.\n')):
        t=sub(t,'pub(super) fn '+n+'(',d+'pub fn '+n+'(')
    return t
move('🧱️step-group',step_group)
def hits(t):
    t=sub(t,'use super::*;\n','use super::fields::Field;\n')
    t=sub(t,'pub(super) struct HitPoints','pub struct HitPoints')
    return t.replace('pub(super) fn','pub fn')
move('🎯️hit-points',hits)
def cut(t):
    t=sub(t,'use super::*;\n','''use std::mem::size_of;

use neural_engine::{Dictionary, Value};
use semio_framework_3d_brep_engine::SolidPublication;
'''+V+'''{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand, ValueError, ValueRefusalKind};
'''+V+'''retained_clone::retained_clone_grant_admits;
use semio_s_spatial_kernel_semio_session::Session;

use super::inputs::{dictionary_depth, geometry_atom_handle, geometry_handle};
use super::item;
''')
    t=sub(t,'pub(super) struct CompoundCutDraft','/// 🔪️ The retained fold of rectangular tools into one stock.\npub struct CompoundCutDraft')
    return t.replace('pub(super) fn','pub fn')
move('🔪️compound-cut',cut)
for d in ['🧊️deconstruct/🎯️labels','🧾️topology-output','🧊️deconstruct','🧭️distance-search','🧱️step-group','🎯️hit-points','🔪️compound-cut']:
    os.rmdir(B+'/'+d)

a=root.index('#[path = "🧮️kernel-adapter/🦀️.rs"]')
b=root.index('#[derive(semio_framework_value::RetireOwned)]\nenum TopologyOutput')
mods='''#[path = "🧮️kernel-adapter/🦀️.rs"]
mod kernel_adapter;
use kernel_adapter::KernelRun;
#[path = "🔀️cuts/🦀️.rs"]
mod cuts;
#[path = "📣️notices/🦀️.rs"]
mod notices;
use notices::{Adjustment, Adjustments};
#[path = "✂️split/🦀️.rs"]
mod split;
#[path = "✂️section-faces/🦀️.rs"]
mod section_faces;

'''
root=root[:a]+mods+root[b:]

head_a=root.index('use neural_engine::')
head_b=root.index('#[path = "🧮️kernel-adapter')
head=root[head_a:head_b]
rest=root[:head_a]+'\0'+root[head_b:]
others=''.join(read(B+'/'+d+'/🦀️.rs') for d in ['🔀️cuts','✂️split','✂️section-faces'])
# names each importing file takes from the root through `super::*`
def used(n): return re.search(r'(?<![\w.])'+n+r'\b',rest.replace('\0','')+others) is not None
out=[]
for stmt in re.findall(r'use [^;]+;',head):
    m=re.match(r'use ([\w:]+)::\{(.*)\};$',stmt,re.S)
    if m:
        items=[i.strip() for i in m[2].split(',') if i.strip()]
    else:
        m=re.match(r'use ([\w:]+)::(\w+);$',stmt); items=[m[2]]
    kept=[i for i in items if used(i.split(' as ')[-1])]
    dropped=[i for i in items if i not in kept]
    if dropped: print('dropped',m[1],dropped)
    if kept: out.append('use %s::%s;'%(m[1],'{'+', '.join(kept)+'}' if len(kept)>1 else kept[0]))
def stage(path,names):
    kept=[n for n in names if used(n.split(' as ')[-1])]
    if set(names)-set(kept): print('unused stage',path,set(names)-set(kept))
    if kept: out.append('use semio_s_plugin_flow_brep_original_jobs_stages::%s%s;'%(path,'{'+', '.join(kept)+'}' if len(kept)>1 else kept[0]))
for m in ['distance_search','step_group']: out.append('use semio_s_plugin_flow_brep_original_jobs_stages::%s;'%m)
stage('compound_cut::',['CompoundCutDraft'])
stage('deconstruct::',['DeconstructOutput'])
stage('fields::',['Field','QueryOutput'])
stage('hit_points::',['HitPoints'])
stage('inputs::',inputs)
stage('topology_output::',['TopologyOutput as TopologyListOutput'])
stage('',base)
root=rest.replace('\0','\n'.join(out)+'\n\n')
root=sub(root,'//! 〰️ Original geometry production over admitted session and dictionary storage.\n','//! 〰️ Original geometry production over admitted session and dictionary storage: the operator selection and the job that\n//! drives the stages of `semio_s_plugin_flow_brep_original_jobs_stages`.\n')
write(B+'/🦀️.rs',root)

M=B+'/📦️packages/🦀️rust/Cargo.toml'
c=read(M)
c=sub(c,'semio-framework-replication-history-index = { path = "../../../../../../../../🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🗂️index/📦️packages/🦀️rust" }\n','semio-s-plugin-flow-brep-original-jobs-stages = { path = "../../🪜️stages/📦️packages/🦀️rust" }\n')
write(M,c)
dep=lambda n:[l for l in read(B+'/../〰️analytic-curves/📦️packages/🦀️rust/Cargo.toml').split('\n') if l.startswith(n)]
up='../../../../../../../../../🧰️framework/'
low=f'''[package]
workspace = "../../../.."
name = "semio-s-plugin-flow-brep-original-jobs-stages"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Input reads, result fields and stepped sub-jobs beneath the original geometry operator jobs of the Flow BRep extension"

[lints]
workspace = true

[package.metadata.semio]
role = "library"

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-3d-brep-engine = {{ path = "{up}🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️packages/🦀️rust" }}
semio-framework-trace = {{ path = "{up}🔨️modules/⏱️trace/📦️packages/🦀️rust" }}
semio-framework-value = {{ path = "{up}🔨️modules/🌱️value/📦️packages/🦀️rust" }}
semio-s-artifact-stdio-step-geometry.workspace = true
semio-s-spatial-kernel-semio-session.workspace = true
neural_engine = {{ path = "{up}🛍️products/💻️os/🔨️modules/🧠️neural/⚙️engine/📦️packages/🦀️rust", package = "semio-os-kernel-neural-engine" }}
semio-framework-replication-history-index = {{ path = "{up}🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🗂️index/📦️packages/🦀️rust" }}
'''
write(L+'/📦️packages/🦀️rust/Cargo.toml',low)
write(L+'/📦️packages/🦀️rust/📋️project.json','{\n  "name": "@semio-tech/semio-s-plugin-flow-brep-original-jobs-stages",\n  "tags": [\n    "rust"\n  ]\n}\n')
