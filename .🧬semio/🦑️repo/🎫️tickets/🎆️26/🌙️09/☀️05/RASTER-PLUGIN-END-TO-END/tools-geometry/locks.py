import json,os,re,glob,collections
P='🧰️framework/🔨️modules/🗺️surface/🎨️paint'
D=P+'/🕹️transform-tool/📦️packages/🦀️rust'
open(D+'/📋️project.json','w',encoding='utf-8').write('{\n  "name": "@semio-tech/framework-surface-paint-transform-rs",\n  "tags": [\n    "scope:framework",\n    "language:rust"\n  ]\n}\n')
s=open('📋️build-owners.json',encoding='utf-8').read()
m=re.search(r'    \{\n      "name": "@semio-tech/framework-surface-paint-transform-gesture-rs",.*?\n    \},\n',s,re.S)
assert m
entry=m.group(0).replace('transform-gesture','transform').replace('🔄️transform/','🕹️transform-tool/').replace('🔄️transform-gesture/','🕹️transform-tool/')
s=s[:m.end()]+entry+s[m.end():]
json.loads(s); open('📋️build-owners.json','w',encoding='utf-8').write(s)
print(entry)
new='semio-framework-surface-paint-transform'
wanted=['semio-framework-canvas','semio-framework-pixels','semio-framework-pixels-resample','semio-framework-surface-paint-compositing','semio-framework-surface-paint-document','semio-framework-surface-paint-pixel-keys','semio-framework-surface-paint-snapping','semio-framework-surface-paint-transform-gesture','serde','serde_json']
done=[]
for f in ['Cargo.lock','🧰️framework/Cargo.lock','✏️s/Cargo.lock','🌎️hub/Cargo.lock','✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock','✏️s/🧑‍💻dev/💡️services/Cargo.lock','✏️s/🔌️plugins/🌍️gis/🏭️bridge/Cargo.lock','✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/Cargo.lock','✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock','✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock']+[p for p in glob.glob('✏️s/🔌️plugins/🖨️raster/**/Cargo.lock',recursive=True)]:
    if not os.path.exists(f): continue
    t=open(f,encoding='utf-8').read()
    parts=t.split('[[package]]\n')
    if any(f'name = "{new}"\n' in b for b in parts): continue
    idx=[i for i,b in enumerate(parts) if b.startswith('name = "semio-framework-surface-paint"\n')]
    if not idx: continue
    i=idx[0]
    head,_,rest=parts[i].partition('dependencies = [\n'); body,end,tail=rest.partition(']\n')
    deps=[l.strip().strip(',').strip('"') for l in body.splitlines()]
    mine=[]
    for w in wanted:
        hit=[d for d in deps if d==w or d.startswith(w+' ')]
        assert hit,(f,w); mine.append(hit[0])
    deps.append(new); deps.sort()
    parts[i]=head+'dependencies = [\n'+''.join(f' "{d}",\n' for d in deps)+']\n'+tail
    block=f'name = "{new}"\nversion = "0.1.0"\ndependencies = [\n'+''.join(f' "{d}",\n' for d in sorted(mine))+']\n\n'
    j=i+1
    while j<len(parts) and re.match(r'name = "([^"]+)"',parts[j]).group(1)<new: j+=1
    if j==len(parts): parts[j-1]=parts[j-1].rstrip('\n')+'\n\n'; block=block.rstrip('\n')+'\n'
    parts.insert(j,block)
    open(f,'w',encoding='utf-8').write('[[package]]\n'.join(parts)); done.append(f)
print(len(done),'locks'); print('\n'.join(done))
