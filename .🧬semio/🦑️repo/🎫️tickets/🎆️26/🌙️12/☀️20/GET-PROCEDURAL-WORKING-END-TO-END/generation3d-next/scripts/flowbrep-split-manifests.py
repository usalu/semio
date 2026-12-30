import os,re
B='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep'
os.chdir(B)
rp='📦️packages/🦀️rust/Cargo.toml'
root=open(rp).read()
mesh=open('🥽️mesh/📦️packages/🦀️rust/Cargo.toml').read()
jobs=open('〰️analytic-curves/📦️packages/🦀️rust/Cargo.toml').read()
def line(key,src):
    m=re.search(r'^'+re.escape(key)+r'(?:\.workspace| =)[^\n]*$',src,re.M); assert m,key
    l=m[0]
    return l
def deep(key):
    if key=='semio-s-plugin-flow-brep-mesh': return key+' = { path = "../../../🥽️mesh/📦️packages/🦀️rust" }'
    if key=='semio-s-plugin-flow-brep-original-jobs': return key+' = { path = "../../../〰️analytic-curves/📦️packages/🦀️rust" }'
    if key=='semio-s-plugin-flow-brep-modelling': return key+' = { path = "../../../🧭️modelling/📦️packages/🦀️rust" }'
    l=line(key,root)
    return l.replace('path = "../../','path = "../../../') if 'path = "' in l else l
def manifest(name,desc,deps,extra=''):
    return f'''[package]
workspace = "../../.."
name = "{name}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "{desc}"

[lints]
workspace = true

[package.metadata.semio]
role = "library"

[lib]
path = "../../🦀️.rs"
{extra}
[dependencies]
'''+''.join(deep(d)+'\n' for d in deps)
os.makedirs('🧭️modelling/📦️packages/🦀️rust'); os.makedirs('🛠️operators/📦️packages/🦀️rust')
open('🧭️modelling/📦️packages/🦀️rust/Cargo.toml','w').write(manifest('semio-s-plugin-flow-brep-modelling','Staged modelling operators of the Flow BRep extension: planes, curve paths, selection, slicing and holes',
 ['semio-framework-3d-brep-analysis','semio-framework-3d-brep-curve','semio-framework-3d-brep-engine','semio-framework-3d-brep-representation','semio-framework-3d-brep-surface','semio-framework-3d-brep-tolerance','semio-framework-3d-brep-vector','semio-framework-job','semio-framework-value','semio-s-plugin-flow-brep-mesh','semio-s-spatial-kernel-semio-session','flow','neural_engine']))
open('🛠️operators/📦️packages/🦀️rust/Cargo.toml','w').write(manifest('semio-s-plugin-flow-brep-operators','Direct operators of the Flow BRep extension with their direct route',
 ['semio-framework-3d-brep-boolean','semio-framework-3d-brep-engine','semio-framework-mesh-engine','semio-framework-value','semio-s-artifact-stdio-semio-brep-export','semio-s-artifact-stdio-semio-brep-import','semio-s-artifact-stdio-step-geometry','semio-s-plugin-flow-brep-mesh','semio-s-plugin-flow-brep-modelling','semio-s-plugin-flow-brep-original-jobs','semio-s-spatial-kernel-semio-session','semio-os-flow-mesh','flow','neural_engine'],
 '\n[features]\ntestkit = []\n')+'\n[dev-dependencies]\nserde_json.workspace = true\n')
for k in ['semio-framework-3d-brep-vector','semio-framework-3d-brep-curve','semio-framework-3d-brep-surface','semio-framework-3d-brep-tessellation','semio-framework-3d-brep-tolerance','semio-framework-3d','semio-framework-3d-brep-analysis','semio-framework-3d-brep-engine','semio-framework-3d-brep-boolean','semio-s-artifact-stdio-semio-brep-export','semio-s-artifact-stdio-semio-brep-import','semio-s-artifact-stdio-step-geometry','semio-s-plugin-flow-brep-original-jobs']:
    root=root.replace(line(k,root)+'\n','',1)
root=root.replace('testkit = []','testkit = ["semio-s-plugin-flow-brep-operators/testkit"]')
a='semio-s-plugin-flow-brep-mesh = { path = "../../🥽️mesh/📦️packages/🦀️rust" }\n'
root=root.replace(a,a+'semio-s-plugin-flow-brep-modelling = { path = "../../🧭️modelling/📦️packages/🦀️rust" }\nsemio-s-plugin-flow-brep-operators = { path = "../../🛠️operators/📦️packages/🦀️rust" }\n')
open(rp,'w').write(root)
sp='📦️packages/🦀️rust/📜️script.ts'; t=open(sp).read()
a='"semio-s-plugin-flow-brep-mesh", '; assert a in t
open(sp,'w').write(t.replace(a,a+'"semio-s-plugin-flow-brep-operators", '))
