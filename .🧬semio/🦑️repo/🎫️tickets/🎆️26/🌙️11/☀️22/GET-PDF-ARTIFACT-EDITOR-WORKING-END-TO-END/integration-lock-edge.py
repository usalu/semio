import json,hashlib,os,re
T=os.path.dirname(os.path.abspath(__file__)); A=f"{T}/STAGE-ALL"
m=json.load(open(f"{A}/stage.json"))
for rel in ["✏️s/Cargo.lock","✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.lock","✏️s/🔌️plugins/✒️writer/🏭️bridge/Cargo.lock","🌎️hub/Cargo.lock"]:
    src=open(rel,'rb').read(); s=src.decode()
    blocks=s.split('\n\n'); n=0
    assert 'name = "semio-framework-deflate"' in s,rel
    for i,b in enumerate(blocks):
        if 'name = "semio-s-artifact-stdio-pdf-native-save-graph"\n' in b and ' "semio-framework-deflate",' not in b:
            head,rest=b.split('dependencies = [\n',1); deps,tail=rest.split('\n]',1)
            d=sorted(deps.split('\n')+[' "semio-framework-deflate",'],key=lambda l:l.strip().strip(',').strip('"'))
            blocks[i]=head+'dependencies = [\n'+'\n'.join(d)+'\n]'+tail; n+=1
    assert n==1,(rel,n)
    b=hashlib.sha256(src).hexdigest()
    os.makedirs(os.path.dirname(f"{A}/tree/{rel}"),exist_ok=True)
    open(f"{A}/tree/{rel}",'w').write('\n\n'.join(blocks)); open(f"{A}/base/{b}",'wb').write(src); m["bases"][rel]=b
    print("ok",rel)
json.dump(m,open(f"{A}/stage.json","w"),indent=1,ensure_ascii=False)
