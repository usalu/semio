import os, re
B='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep'
os.chdir(B)
rd=lambda p: open(p,encoding='utf-8').read()
def wr(p,t):
    os.makedirs(os.path.dirname(p) or '.',exist_ok=True)
    open(p,'w',encoding='utf-8').write(t)
def cut(t,a,b):
    i=t.index(a); j=t.index(b,i); return t[:i]+t[j:], t[i:j]
M,O='🧭️modelling','🛠️operators'
modelling=['⏳️staged','🗺️planes','〽️paths','🧲️selection','🍰️slicing','🕳️holes']
opsdirs=['🔶️primitives-curves-surfaces-and-sweeps','🔪️booleans-and-transforms','🧲️features-intersect-evaluate-and-topology','📏️measure-utilities-and-io','🛟️direct-route']
os.makedirs(M); os.makedirs(O)
for d in modelling: os.rename(d,f'{M}/{d}')
for d in opsdirs: os.rename(d,f'{O}/{d}')

root=rd('🦀️.rs')
root,macros=cut(root,'macro_rules! hold_created_geometry {','// #region 🔖️Primitives')
a=root.index('// #region 🔖️Primitives'); b=root.index('#[path = "🧾️register-operators/🦀️.rs"]')
block=root[a:b]; root=root[:a]+'@@MODS@@'+root[b:]

features=f'{O}/🧲️features-intersect-evaluate-and-topology/🦀️.rs'
bt='🧾️register-operators/🧮️booleans-transforms-and-solid-features/🦀️.rs'
t=rd(bt); t,variable=cut(t,'// 🎯️ Every selected edge','/// ➗');wr(bt,t)
sp='🧾️register-operators/🧊️schemas-primitives-and-curves/🦀️.rs'
t=rd(sp); t,decon=cut(t,'struct RetainedBrepDeconstruct(','/// 📦 Registers');wr(sp,t)
variable=variable.strip().split('\n')
assert variable[0].startswith('//') and variable[1].startswith('geo_operation!')
variable='/// 🎯️ '+variable[0].split('🎯️ ',1)[1]+'\n'+variable[1]+'\n'
decon='/// 🧊️ The brep deconstruct node: the topology of one geometry as typed outputs.\n'+decon.replace('struct RetainedBrepDeconstruct(SessionCapture);','pub struct RetainedBrepDeconstruct(pub SessionCapture);').strip()+'\n'
f=rd(features).rstrip('\n')+'\n\n'+variable+'\n'+decon
wr(features,f)

for d in opsdirs[:4]:
    p=f'{O}/{d}/🦀️.rs'; t=rd(p)
    t=t.replace('pub(super) struct $name(pub(super) SessionCapture);','pub struct $name(pub SessionCapture);')
    t=re.sub(r'pub\(super\) struct (\w+)\(pub\(super\) SessionCapture\);',r'pub struct \1(pub SessionCapture);',t)
    wr(p,t)
macros=macros.replace('pub(super) struct $name(pub(super) SessionCapture);','pub struct $name(pub SessionCapture);')

block=block.replace('// #region 🔖️Primitives\n\n','').replace('// #endregion 🔖️Primitives\n\n','')
i=block.index('#[path = "⏳️staged/🦀️.rs"]'); j=block.index('#[path = "🛟️direct-route/🦀️.rs"]')
opmods=block[:i].rstrip('\n')
tail=block[j:]; k=tail.index('#[path = "🗺️planes/🦀️.rs"]')
droute=tail[:k].rstrip('\n')
opmods=re.sub(r'^use (\w+::)',r'pub use \1',opmods,flags=re.M)
feat_extra='pub use features_intersect_evaluate_and_topology::{FilletVariableSelected, RetainedBrepDeconstruct};'
opmods=opmods.replace('#[path = "📏️measure-utilities-and-io/🦀️.rs"]',feat_extra+'\n\n#[path = "📏️measure-utilities-and-io/🦀️.rs"]')

opslib='''//! 🛠️ Direct operators of the Flow BRep extension: one [`Operator`] per kernel operation, with the direct route that steps
//! the ones behind which a staged plan exists. The extension registers them.

use semio_s_spatial_kernel_semio_session::*;
use semio_os_flow_mesh::*;
use neural_engine::{channel_output, Dictionary, EvalError, Operator, Value};
use semio_framework_3d_brep_boolean::BooleanOp;
use semio_framework_3d_brep_engine::BrepKernel;
use semio_s_plugin_flow_brep_mesh::retire_geometry_capture;
use semio_s_plugin_flow_brep_modelling::staged;
use semio_s_plugin_flow_brep_original_jobs as original_jobs;

'''+macros.rstrip('\n')+'\n\n'+opmods+'\n\n'+droute+'\n'
wr(f'{O}/🦀️.rs',opslib)

wr(f'{M}/🦀️.rs','''//! 🧭️ Staged modelling operators of the Flow BRep extension: stepped execution, planes, curve paths, topology selection,
//! slicing and holes.

#[path = "⏳️staged/🦀️.rs"]
pub mod staged;
#[path = "🗺️planes/🦀️.rs"]
pub mod planes;
#[path = "〽️paths/🦀️.rs"]
pub mod paths;
#[path = "🧲️selection/🦀️.rs"]
pub mod selection;
#[path = "🍰️slicing/🦀️.rs"]
pub mod slicing;
#[path = "🕳️holes/🦀️.rs"]
pub mod holes;
''')

root=root.replace('@@MODS@@','''pub use semio_s_plugin_flow_brep_modelling::{holes, paths, planes, selection, slicing, staged};
#[cfg(feature = "testkit")]
pub use semio_s_plugin_flow_brep_operators::{certified_routes_only, direct_route_is_stepped, direct_routes_only, CertifiedRoutesOnly, DirectRoutesOnly};
use semio_s_plugin_flow_brep_operators::*;

''')
root,_=cut(root,'// #region 🔖️Topology','use semio_s_plugin_flow_brep_mesh as mesh;')
for line in ['use semio_framework_3d_brep_boolean::BooleanOp;\n','use semio_s_plugin_flow_brep_mesh::retire_geometry_capture;\n','use semio_framework_3d_brep_engine::BrepKernel;\n','\nuse semio_s_plugin_flow_brep_original_jobs as original_jobs;\n']:
    assert line in root,line; root=root.replace(line,'')
root=root.replace('use neural_engine::{channel_output, ChannelSpec, Dictionary, EvalError, Operator, OperatorImpl, OperatorInfo, Registry, Value};','use neural_engine::{ChannelSpec, Operator, OperatorImpl, OperatorInfo, Registry, Value};')
wr('🦀️.rs',root)
