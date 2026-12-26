import sys,os,hashlib,subprocess,collections
O=sys.argv[1];rows=[]
for t in ('ffm','ffab','ff','ffbase','sv'):
    for l in open(f'{O}/{t}.tsv',encoding='utf8',errors='surrogateescape'):
        m,s,k,rel=l.rstrip('\n').split('\t',3); p=os.path.expanduser(f'~/.{t}/{rel}')
        try:b=open(p,'rb').read()
        except OSError:continue
        rows.append((t,k,rel,hashlib.sha1(b'blob %d\0'%len(b)+b).hexdigest(),int(s),float(m)))
q='\n'.join({r[3] for r in rows})+'\n'
o=subprocess.run(['git','cat-file','--batch-check'],input=q.encode(),stdout=subprocess.PIPE).stdout.decode().split('\n')
missing={l.split()[0] for l in o if l.endswith('missing')}
seen={}
with open(f'{O}/only-there.tsv','w',encoding='utf8',errors='surrogateescape') as f:
    for t in ('ffm','ffab','ff','ffbase','sv'):
        R=[r for r in rows if r[0]==t]; U=[r for r in R if r[3] in missing]
        new=[r for r in U if r[3] not in seen]
        for r in new: seen[r[3]]=t
        for r in U: f.write('\t'.join(map(str,r))+'\n')
        ext=collections.Counter(os.path.splitext(r[2])[1] or '-' for r in U).most_common(6)
        top=collections.Counter('/'.join(r[2].split('/')[:3]) for r in U).most_common(5)
        print(f'.{t}: differs {len(R)}, not in git history {len(U)} ({len(new)} not in an earlier listed tree), {sum(r[4] for r in U)/1e6:.0f} MB'); print('   ',ext); [print('   ',n,p) for p,n in top]
