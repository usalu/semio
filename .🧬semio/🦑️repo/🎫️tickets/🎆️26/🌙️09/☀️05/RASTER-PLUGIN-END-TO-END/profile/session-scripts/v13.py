import sys,shutil,pathlib
L,S=map(pathlib.Path,sys.argv[1:3])
R='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🖼️asset-publication/🦀️.rs'
for side in 'ab':
    p=S/side/R;p.parent.mkdir(parents=True,exist_ok=True);shutil.copy(L/R,p)
p=S/'b'/R;t=p.read_text()
for a,b in [('1=>(body.clamp(1,32768),0),','1=>(body.clamp(1,ASSET_HASH_BYTES),0),'),('maximum_copy_bytes.min(32768).min(cx.fuel_remaining()as usize)','maximum_copy_bytes.min(ASSET_HASH_BYTES).min(cx.fuel_remaining()as usize)')]:
    assert t.count(a)==1;t=t.replace(a,b)
lines=t.split('\n');i=max(n for n,l in enumerate(lines) if l.startswith('use '))
lines[i+1:i+1]=['','/// 🧮️ The most image bytes one publication step hashes.','const ASSET_HASH_BYTES:usize=262_144;']
p.write_text('\n'.join(lines))
