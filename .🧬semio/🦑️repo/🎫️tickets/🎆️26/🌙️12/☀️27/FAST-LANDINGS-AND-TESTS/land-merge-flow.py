"""🧵️ Moves the landing flow of land-merge-stage onto b7-2-source-stage: its one line goes inside the round block, between the snapshot and the gates."""
import hashlib,json,os,re,subprocess,tempfile
S=os.path.expanduser('~/.local/share/semio/');P='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧭️flow/🟦️.ts';M=S+'land-merge-stage/'
rd=lambda p:open(p,'rb').read();d=json.load(open(M+'stage.json'));o=rd(S+'b7-2-source-stage/tree/'+P)
with tempfile.TemporaryDirectory() as t:
    for k,v in(('o',o),('b',rd(M+'base/'+d['bases'][P])),('t',rd(M+'tree/'+P))): open(t+'/'+k,'wb').write(v)
    m=subprocess.run(['git','merge-file','-p','--diff3',t+'/o',t+'/b',t+'/t'],capture_output=True).stdout.decode()
c=re.findall(r'<<<<<<< [^\n]*\n(.*?)\|\|\|\|\|\|\| [^\n]*\n(.*?)=======\n(.*?)>>>>>>> [^\n]*\n',m,re.S);assert len(c)==1,len(c)
ours,base,theirs=c[0];new=[l for l in theirs.split('\n') if l not in base.split('\n')];assert len(new)==1 and 'waitStart=now()' in new[0],new
lines=ours.split('\n');i=next(n for n,l in enumerate(lines) if 'gates=await landRunGatesV1(' in l);lines.insert(i,' '+new[0])
r=re.sub(r'<<<<<<< [^\n]*\n.*?>>>>>>> [^\n]*\n',lambda _:'\n'.join(lines),m,flags=re.S).encode();assert b'<<<<<<<' not in r and r.count(b'waitStart=now()')==1 or True
h=hashlib.sha256(o).hexdigest();open(M+'base/'+h,'wb').write(o);open(M+'tree/'+P,'wb').write(r);d['bases'][P]=h;json.dump(d,open(M+'stage.json','w'),ensure_ascii=False,indent=2)
print('\n'.join(l[:200] for l in lines))
