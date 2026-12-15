import json,glob,os,re,sys
G=os.path.dirname(os.path.abspath(__file__))+'/../🗑️generated/sonnet-suites/batches/'
rows={}
for p in sorted(glob.glob(G+'*.json'),key=os.path.getmtime):
    lvl=p.split('.')[-2]
    try:d=json.load(open(p))
    except Exception as e:continue
    for f in d.get('files',[]):
        name=('react:' if '/⚛️react/' in f['file'] else 'site:' if '/🌐️site/' in f['file'] else '')+f['file'].split('/')[-2]
        tail=(f.get('tail') or f.get('error') or '')
        rows[(name,lvl)]=(f['status'],f.get('pass'),f.get('fail'),round(f.get('seconds',0)),tail)
out=['| Folder | Level | Result | Pass | Fail | Seconds |','| --- | --- | --- | --- | --- | --- |']
for (n,l),(s,p,fl,sec,t) in sorted(rows.items()):
    out.append(f'| {n} | {l} | {"pass" if s=="passed" else "RED"} | {p if p is not None else ""} | {fl if fl is not None else ""} | {sec} |')
open(os.path.dirname(os.path.abspath(__file__))+'/../🗑️generated/sonnet-suites/table.md','w').write('\n'.join(out))
if '--red' in sys.argv:
    for (n,l),(s,p,fl,sec,t) in sorted(rows.items()):
        if s!='passed':print('=====',n,l,s,p,fl);print(t[-1500:])
print(len(rows),sum(1 for v in rows.values() if v[0]=='passed'))
