import sys,difflib,os
T=sys.argv[1]; W='🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host'
L='/Users/ueli/Documents/semio/'+W; os.chdir('/private/tmp/l2n'); out=[]
def save(p,new):
    old=open(p,encoding='utf-8').read() if os.path.exists(p) else ''
    out.extend(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+p if old else '/dev/null','b/'+p))
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w',encoding='utf-8').write(new)
o=open(L+'/🏔️terrain-overlay/🦀️.rs',encoding='utf-8').read()
i=o.index('    if let surface_load_status::TerrainLoadStatus::Tiles(counts) = &mut status {'); j=o.index('    let notice = surface_load_status::terrain_load_notice',i)
o=o[:i]+o[j:]
assert 'let mut status = state.terrain.terrain_load_status()?;' in o
o=o.replace('let mut status = state.terrain.terrain_load_status()?;','let status = state.terrain.terrain_load_status()?;')
save(W+'/🏔️terrain-overlay/🦀️.rs',o)
live=open(L+'/🦀️.rs',encoding='utf-8').read(); h=open(W+'/🦀️.rs',encoding='utf-8').read()
k=live.index('#[cfg(not(all(target_arch = "wasm32", target_env = "p2")))]\n#[path = "🏔️terrain-overlay/🦀️.rs"]')
block=live[k:live.index('use terrain_overlay::*;\n',k)+len('use terrain_overlay::*;\n')]
before=live[:k].rstrip('\n').split('\n')
for n in range(1,8):
    anchor='\n'.join(before[-n:])
    if h.count(anchor)==1 and anchor.strip(): break
else: sys.exit('no anchor')
while h.count(anchor)!=1: n+=1; anchor='\n'.join(before[-n:])
h=h.replace(anchor,anchor+'\n'+block,1)
a='use semio_os_infinite_world_interaction::{'
assert h.count(a)>=1
h=h.replace(a,a+'append_terrain_brush_outline, ',1)
save(W+'/🦀️.rs',h)
open(T+'/terrain-overlay-from-live-on-l2n.patch','w',encoding='utf-8').write(''.join(out))
