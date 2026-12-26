import os,sys,datetime
L='/Users/ueli/Documents/semio/'; F='/private/tmp/r7/'
X='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/'
dirs=['🧰️framework/🔨️modules/🗺️surface/🎨️paint','🧰️framework/🔨️modules/🔲️pixels','🧰️framework/🔨️modules/🖼️canvas',X+'✏️editor/🎮️commands/🖌️retouch-stroke',X+'✏️editor/🎮️commands/🎨️paint-commands',X+'🧬️schema/🧬️mutations/🖌️retouch-stroke']
for d in dirs:
    seen=set()
    for base in (L,F):
        for root,_,files in os.walk(base+d):
            if 'node_modules' in root: continue
            for f in files: seen.add(os.path.relpath(os.path.join(root,f),base))
    for p in sorted(seen):
        a,b=L+p,F+p
        if not (p.endswith('.rs') or p.endswith('Cargo.toml') or p.endswith('.json')): continue
        ea,eb=os.path.exists(a),os.path.exists(b)
        if ea and eb and open(a,'rb').read()==open(b,'rb').read(): continue
        t=datetime.datetime.fromtimestamp(os.path.getmtime(a)).strftime('%d %H:%M') if ea else '-'
        print('NEW ' if not eb else 'GONE' if not ea else 'DIFF', t, p.replace('🧰️framework/🔨️modules/','FW/').replace(X,'X/'))
