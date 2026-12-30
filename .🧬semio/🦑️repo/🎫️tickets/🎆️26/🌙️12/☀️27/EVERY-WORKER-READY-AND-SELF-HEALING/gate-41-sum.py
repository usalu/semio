import json,os,hashlib
S=os.path.expanduser('~/.local/share/semio/');C=S+'mesh-41-CHECK-ONLY-stage/tree/'
Z=S+'rust-folder-not-whole-on-41-stage/';print('four files in it:',[open(Z+'tree/'+p,'rb').read()==open(C+p,'rb').read() for p in json.load(open(Z+'stage.json'))['bases']])
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh'
print('launchctl stand-in:',open(C+M+'/🧪️tests/🟦️.ts').read().count('stubLaunchctl('))
rows=sorted(os.path.join(b,n)[len(C):] for b,_,ns in os.walk(C+M) for n in ns)
h=hashlib.sha256()
for p in rows: h.update(p.encode()+b'\0'+hashlib.sha256(open(C+p,'rb').read()).hexdigest().encode()+b'\n')
print(len(rows),'files',h.hexdigest())
