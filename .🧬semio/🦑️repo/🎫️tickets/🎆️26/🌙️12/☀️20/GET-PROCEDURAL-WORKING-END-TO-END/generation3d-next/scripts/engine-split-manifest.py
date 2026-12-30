import os
E='/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine'
up=E+'/📦️packages/🦀️rust/Cargo.toml'
t=open(up,encoding='utf8').read()
head=t[:t.index('[dependencies]')]
def w(n): 
    if n=='semio-framework-pack-json': return 'semio-framework-pack-json = { path = "../../../../../🎒️pack/🔤️json/📦️packages/🦀️rust" }'
    return n+'.workspace = true'
B='semio-framework-3d-brep-'
low=['semio-framework-diagnostic']+[B+x for x in ['native-registry','native-face-publication','kernel-contract','mesh-io','shape-value','vector','tolerance','surface','curve','analysis','intersect','tessellation','validation','construction','boolean','sweep','queries','representation']]+['semio-framework-mesh-engine','semio-framework-value']
upper=['semio-framework-diagnostic',B+'engine-session']+[B+x for x in ['native-registry','native-face-publication','kernel-contract','mesh-io','shape-value','vector','surface','curve','analysis','intersect','validation','construction','solid-boundaries','boolean','sweep','offset','queries','representation']]+['semio-framework-job','semio-framework-mesh-engine','semio-framework-pack-json','semio-framework-value']
open(up,'w',encoding='utf8').write(head+'[dependencies]\n'+'\n'.join(map(w,upper))+'\n\n[dev-dependencies]\n'+B+'tessellation.workspace = true\nserde_json.workspace = true\n')
lp=E+'/🗃️session/📦️packages/🦀️rust/Cargo.toml'
os.makedirs(os.path.dirname(lp))
h=head.replace('workspace = "../../../../../.."','workspace = "../../../../../../.."').replace('name = "semio-framework-3d-brep-engine"','name = "semio-framework-3d-brep-engine-session"')
import re
h=re.sub(r'description = ".*"','description = "The native B-Rep session: the registry owner with its reads, queries, mesh exchange, tessellation admission, publications and direct constructors, below the engine\'s operation jobs"',h)
open(lp,'w',encoding='utf8').write(h+'[dependencies]\n'+'\n'.join(map(w,low))+'\n\n[dev-dependencies]\nsemio-framework-async-macros.workspace = true\nserde_json.workspace = true\n')
