# 🧷️ Declares the dependencies this ticket needs as normal ones; run before builds because the replica resets these files without a record.
import os,re
O='🧰️framework/🛍️products/💻️os/🔨️modules'; P=O+'/🔌️plugin/'; D=P+'📜️declaration/'
C='/📦️packages/🦀️rust/Cargo.toml'
t,v,o='semio-plugin-decl-tool-records','semio-plugin-decl-viewer-actions','semio-plugin-decl-original-read'
index=dict(l.rstrip('\n').split('\t') for l in open(os.path.dirname(os.path.abspath(__file__))+'/🗑️generated/shared/crates.tsv',encoding='utf8'))
want={P+'🧪️tests/🪟️surface-fixture'+C:[t,v,o],P+'🧷️companions/🍎️tests-01'+C:[t],P+'🧷️companions/🥬️tests-05-4'+C:[v,t],P+'🧷️companions/🥦️tests-05-5'+C:[t,v],O+'/🌉️mcp/⚙️plugin-runtime'+C:['serde_json'],O+'/🏪️store/📦️codec/🏭️factory'+C:['semio-framework-artifact-reference'],O+'/🏪️store/🧪️tests/🌈️bin-03'+C:['semio-framework-value-native-decoding-loan'],O+'/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge'+C:['semio-framework-io-base64']}
W=' = { workspace = true }'
E='✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/'
want[E+'🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️simulation-session'+C]=[x+W for x in ('semio-framework-pack-json','semio-framework-value-derive','semio-plugin','pack')]
want[E.rstrip('/')+C]=['semio-s-artifact-energy-model-session'+W]
for m,names in want.items():
    s=before=open(m,encoding='utf8').read()
    for n in names:
        assert '[dependencies]\n' in s,m
        head=s.split('[dependencies]\n',1)[1].split('\n[',1)[0]
        if ' = ' in n:
            if not re.search(r'^'+n.split(' = ')[0]+r'\s*=',head,re.M): s=s.replace('[dependencies]\n','[dependencies]\n'+n+'\n',1)
            continue
        if re.search(r'^'+n+r'\s*=',head,re.M): continue
        found=re.search(r'^'+n+r'\s*=.*\n',s,re.M)
        line=found[0] if found else f'{n} = {{ path = "{os.path.relpath(os.path.dirname(index[n]),os.path.dirname(m))}" }}\n'
        if found: s=s.replace(line,'',1)
        s=s.replace('[dependencies]\n','[dependencies]\n'+line,1)
    s=re.sub(r'\n\[dev-dependencies\]\s*(?=\n\[|\Z)','\n',s)
    if s!=before: open(m,'w',encoding='utf8').write(s); print('dependencies declared again:',m)
