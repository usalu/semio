"""🛟️ Before a landing: is every unsent version that a silent machine holds of the stage's files saved on the hub, byte for byte? Usage: python3 -I unsent-saved.py <stage…>; ends with 0 when all are, 1 with the names otherwise."""
import glob,hashlib,json,os,sys
H=os.path.expanduser('~/.local/share/semio/');P=set()
for s in sys.argv[1:]:
    P|=set(json.load(open(H+s+'/stage.json'))['bases'])|{os.path.relpath(os.path.join(r,x),H+s+'/tree') for r,_,f in os.walk(H+s+'/tree') for x in f}
A=json.load(open(H+'unsealed-2026-12-29/all.json'));n=0;miss=[]
import time
for f in glob.glob(H+'unsealed-2026-12-29/*.saved.tsv'):
    m='g1-'+os.path.basename(f).split('.')[0];known={(r['path'],r['sha256']) for r in A.get(m,[])}
    for l in open(f,errors='replace'):
        c=l.rstrip('\n').split('\t')
        if len(c)>1 and c[0] in P and (c[0],c[1]) not in known:A.setdefault(m,[]).append({'path':c[0],'sha256':c[1],'state':'conflict'})
age=(time.time()-os.path.getmtime(H+'unsealed-2026-12-29/all.json'))/60;print(f'table is {age:.0f} minutes old',"(OLD: the lists of each machine are read beside it)" if age>45 else '')
for m,rows in A.items():
    D=[d for d in glob.glob(H+'*'+m[3:]+'*') if os.path.isdir(d)]
    for r in rows:
        if r['path'] in P and r['state'] in('live-is-base','clean-merge','conflict'):
            n+=1;s=r['sha256']
            if not any(os.path.isfile(f) and hashlib.sha256(open(f,'rb').read()).hexdigest()==s for f in [d+'/tree/'+r['path'] for d in D]+[H+'unsealed-2026-12-29/texts/'+s]):miss.append((m,r['state'],s[:8],r['path'][-90:]))
print(len(P),'paths;',n,'unsent versions; not found on the hub:',len(miss));[print(' ',*x) for x in miss];sys.exit(1 if miss else 0)
