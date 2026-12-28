"""🗑️ Checks the deletes of a stage against the live tree: did a deleted file change since the base was taken, and does a live file that the stage neither deletes nor rewrites still name it (relative import, mod path, manifest, any text with its folder and name)? Usage: python3 -I deletes-check.py <stage>"""
import hashlib,json,os,re,sys
S=os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/';R='/Users/ueli/Documents/semio/';d=json.load(open(S+'stage.json'));dele=d['deletes'];own=set(d['bases'])
for p in dele:
    live=open(R+p,'rb').read() if os.path.isfile(R+p) else None;h=d['bases'].get(p);print('same' if live is not None and hashlib.sha256(live).hexdigest()==h else 'GONE on live' if live is None else 'CHANGED since the base',p.split('🔨️modules/')[-1][-120:])
tails={p:'/'.join(p.split('/')[-2:]) for p in dele};folders={p:os.path.dirname(p) for p in dele};hits=[]
skip={'node_modules','.git','.cache','target','dist','🗑️generated','🎫️tickets'}
for top in ('🧰️framework','✏️s','🌎️hub','.storybook','.github','.devcontainer'):
    for at,ds,fs in os.walk(R+top):
        ds[:]=[x for x in ds if x not in skip]
        for f in fs:
            if not re.search(r'\.(ts|tsx|mjs|js|json|rs|toml|py|md|yml|yaml|sh)$',f): continue
            q=os.path.join(at,f)[len(R):]
            if q in dele: continue
            src=S+'tree/'+q if q in own else R+q
            try: t=open(src,encoding='utf8').read()
            except (UnicodeDecodeError,FileNotFoundError): continue
            for p,tail in tails.items():
                if tail in t: hits.append((q,p,'full' if p.split('🔨️modules/')[-1] in t else 'tail'))
            for m in re.finditer(r'''["'](\.{1,2}/[^"'\n]+)["']''',t):
                g=os.path.normpath(os.path.join(os.path.dirname(q),m[1]))
                if g in tails: hits.append((q,g,'import'))
for q,p,k in sorted(set(hits)): print(k,'|',q[-110:],'->',p[-80:])
print('references',len(set(hits)))
