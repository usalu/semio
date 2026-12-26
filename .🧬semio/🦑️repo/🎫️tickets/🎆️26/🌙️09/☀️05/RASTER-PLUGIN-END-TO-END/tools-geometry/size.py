import re,os,glob,subprocess
def walk(f,seen,is_root=False):
    f=os.path.normpath(f)
    if f in seen or not os.path.exists(f): return 0
    seen.add(f); s=open(f).read(); n=len(s.encode()); d=os.path.dirname(f)
    for m in re.finditer(r'((?:#\[[^\]]*\]\s*)*)(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;',s):
        if 'cfg(test)' in m.group(1) or 'cfg(all(test' in m.group(1): continue
        p=re.search(r'path\s*=\s*"([^"]+)"',m.group(1))
        if p: n+=walk(os.path.join(d,p.group(1)),seen)
    return n
for name,cargo_glob in [('session','✏️s/🔌️plugins/🖨️raster/**/🧠️session/📦️packages/🦀️rust/Cargo.toml'),('view-aids','✏️s/🔌️plugins/🖨️raster/**/🧭️view-aids/📦️packages/🦀️rust/Cargo.toml'),('commands','✏️s/🔌️plugins/🖨️raster/**/✏️editor/🎮️commands/📦️packages/🦀️rust/Cargo.toml'),('editor','✏️s/🔌️plugins/🖨️raster/**/✏️editor/📦️packages/🦀️rust/Cargo.toml'),('panels','✏️s/🔌️plugins/🖨️raster/**/📌️panels/📦️packages/🦀️rust/Cargo.toml'),('paint','🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/Cargo.toml')]:
    for c in glob.glob(cargo_glob,recursive=True):
        lib=re.search(r'\[lib\][^\[]*?path\s*=\s*"([^"]+)"',open(c).read()).group(1)
        seen=set(); n=walk(os.path.join(os.path.dirname(c),lib),seen); print(name,n,len(seen))
