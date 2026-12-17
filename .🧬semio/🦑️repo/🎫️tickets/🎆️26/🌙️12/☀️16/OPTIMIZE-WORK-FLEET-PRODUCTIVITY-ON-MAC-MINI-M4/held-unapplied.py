import json,hashlib,os,sys,collections,glob
root='/Users/ueli/Documents/semio';store='/Users/Shared/semio-store/v1'
def sha(p):
    try:
        h=hashlib.sha256();h.update(open(p,'rb').read());return h.hexdigest()
    except Exception:return None
rows={}
with open(root+'/.cache/f/held-stale.jsonl','rb') as f:
    f.seek(0,2);f.seek(f.tell()-45_000_000);f.readline()
    for l in f:
        try:r=json.loads(l)
        except:continue
        if r.get('wallMs',0)>=1797501600000 and r.get('reason')=='publish-held' and r.get('operation')=='put':rows[(r['origin'],r['path'])]=r
bytes_of={}
for f in glob.glob(store+'/origins/*/segments/*.jsonl'):
    for l in open(f,errors='replace'):
        if '"put"' in l:
            try:e=json.loads(l)
            except:continue
            bytes_of[e['hlc']]=e.get('bytes')
out=[];c=collections.Counter()
for (o,p),r in rows.items():
    cur=sha(os.path.join(root,p))
    if cur==r['sha256']:continue
    blob=os.path.exists(f"{store}/blobs/{r['sha256'][:2]}/{r['sha256']}")
    k='head' if cur==r.get('head') else 'other' if cur else 'missing'
    c[(o,k,'blob' if blob else 'noblob')]+=1
    out.append({**r,'cur':cur,'kind':k,'blob':blob,'bytes':bytes_of.get(r['hlc'])})
for k,v in sorted(c.items()):print(k,v)
json.dump(out,open('🗑️generated/held-unapplied.json','w'),ensure_ascii=False)
