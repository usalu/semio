"""📏️ The authored Rust of crates against their declared source boundary, following `mod` and `#[path]` from the library root; modules behind `#[cfg(test)]` do not count. Usage: crate-size.py <root> <Cargo.toml>…"""
import os,re,sys
def walk(path,seen):
    path=os.path.normpath(path)
    if path in seen: return
    text=open(path,encoding='utf8').read(); seen[path]=len(text.encode()); here=os.path.dirname(path)
    for test,target,name in re.findall(r'(#\[cfg\(test\)\]\s*)?(?:#\[path = "([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))? )?mod (\w+);',text):
        if test: continue
        own=os.path.splitext(os.path.basename(path))[0]; inner=here if own in('lib','mod','main') or target else os.path.join(here,own)
        for found in ([os.path.join(here,target)] if target else [os.path.join(inner,name+'.rs'),os.path.join(inner,name,'mod.rs')]):
            if os.path.exists(found): walk(found,seen)
bad=0
for manifest in sys.argv[2:]:
    path=os.path.join(sys.argv[1],manifest); text=open(path,encoding='utf8').read(); part=lambda name:(re.search(r'^\['+re.escape(name)+r'\]\n(.*?)(?=^\[|\Z)',text,re.M|re.S) or [None,''])[1]
    limit={k:int(v) for k,v in re.findall(r'(\w+)\s*=\s*(\d+)',part('package.metadata.semio.rust-source-boundary'))}; root=re.search(r'^path\s*=\s*"([^"]+)"',part('lib'),re.M); name=re.search(r'^name\s*=\s*"([^"]+)"',part('package'),re.M)
    if not limit or not root or not name: continue
    seen={}; walk(os.path.join(os.path.dirname(path),root[1]),seen); size=sum(seen.values())
    over=size>limit['maxSourceBytes'] or len(seen)>limit['maxSourceFiles']; bad+=over
    if over or len(sys.argv)<9: print('OVER' if over else 'ok',size,'of',limit['maxSourceBytes'],'bytes,',len(seen),'of',limit['maxSourceFiles'],'files',name[1])
sys.exit(1 if bad else 0)
