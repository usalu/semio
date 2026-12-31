"""📦️ Which git pack files the shared record still names (last entry of each path over all journals), whether their content lies in the store with the right size, and what each worker publishes about its pack folder. Reads only. Usage: pack-heads.py [--sha]  (--sha also reads the content of the .idx/.rev/.keep files and of packs below 100 MB)"""
import hashlib,json,os,sys,time
S='/Users/Shared/semio-store/v1/';P='.git/objects/pack/';head={}
for o in sorted(os.listdir(S+'origins')):
    d=S+'origins/'+o+'/segments/'
    if not os.path.isdir(d):continue
    for n in sorted(os.listdir(d)):
        if n.startswith('._') or not n.endswith('.jsonl'):continue
        with open(d+n,'rb') as f:
            for l in f:
                if b'objects/pack/' not in l:continue
                try:e=json.loads(l)
                except ValueError:continue
                p=e.get('path') or ''
                if p.startswith(P) and (p not in head or e['hlc']>head[p]['hlc']):head[p]={**e,'origin':o}
live={p:e for p,e in head.items() if (e.get('operation') or e.get('op'))!='delete'}
print(len(head),'pack paths in the journals,',len(live),'still named')
for p,e in sorted(live.items(),key=lambda x:x[0]):
    sha=e.get('sha256');b=S+'blobs/'+sha[:2]+'/'+sha if sha else None;ok=b and os.path.exists(b);size=os.path.getsize(b) if ok else None;word=''
    if ok and '--sha' in sys.argv and size<1e8:word='checksum '+('right' if hashlib.sha256(open(b,'rb').read()).hexdigest()==sha else 'WRONG')
    print(' ',p[len(P):],e['origin'],time.strftime('%d. %T',time.localtime(int(e['hlc'].split('-')[0])/1000)),'in store' if ok else 'NOT IN STORE',size,'journal size',e.get('size') or e.get('bytes'),'on hub' if os.path.exists('/Users/ueli/Documents/semio/'+p) else 'not on hub',word)
