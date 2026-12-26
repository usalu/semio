import os,difflib,sys
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
A='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster'
F=A+'/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges'
os.chdir('/private/tmp/l2')
out=[]
def edit(path,fn):
    old=open(path,encoding='utf-8').read(); new=fn(old); assert new!=old,path
    out.extend(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+path,'b/'+path))
    open(path,'w',encoding='utf-8').write(new)
def once(t,a,b):
    assert t.count(a)==1,(a,t.count(a)); return t.replace(a,b)
edit(F+'/🦀️.rs',lambda t:once(t,'pub use losses::{raster_export_losses, RASTER_EXPORT_LOSSES};\n','pub use losses::{raster_export_losses, RASTER_EXPORT_LOSSES};\n\n#[path = "🧩️append/🦀️.rs"]\nmod append;\npub use append::raster_document_append_mutations;\n'))
new=['semio-s-artifact-raster-raster-mutations-layer-props','semio-s-artifact-raster-raster-mutations-layers','semio-s-artifact-raster-raster-mutations-pixels']
line='semio-s-artifact-raster-raster-mutations = { workspace = true }\n'
edit(F+'/📦️packages/🦀️rust/Cargo.toml',lambda t:once(t,line,line+''.join(n+' = { workspace = true }\n' for n in new)))
def lock(t):
    blocks=t.split('[[package]]')
    hit=[i for i,b in enumerate(blocks) if '\nname = "semio-s-artifact-raster-raster-io-formats"\n' in b]
    assert len(hit)==1
    head,sep,rest=blocks[hit[0]].partition('dependencies = [\n'); body,end,tail=rest.partition(']\n')
    deps=body.splitlines(True)
    add=new+['semio-framework-value-native-owned']
    have={d.strip().strip(',').strip('"') for d in deps}
    deps+= [f' "{n}",\n' for n in add if n not in have]
    deps.sort(key=lambda d:d.strip().strip(',').strip('"'))
    blocks[hit[0]]=head+sep+''.join(deps)+end+tail
    return '[[package]]'.join(blocks)
edit('🌎️hub/Cargo.lock',lock)
edit(A+'/Cargo.lock',lock)
open(T+'/raster-io-formats-append-on-l2.patch','w',encoding='utf-8').write(''.join(out))
