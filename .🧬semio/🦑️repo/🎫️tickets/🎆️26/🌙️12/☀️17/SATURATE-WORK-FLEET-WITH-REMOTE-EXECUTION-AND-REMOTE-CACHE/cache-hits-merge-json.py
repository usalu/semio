"""🧩️ Key-level three-way merge of one compact JSON file from several stages onto live, then into a combined stage. usage: <out-stage> <file>[,<file>...] <stage>... -- <stages merged by cache-hits-merge-stages.py>"""
import json,hashlib,os,shutil,subprocess,sys,tempfile
out,paths=sys.argv[1],sys.argv[2].split(',')
cut=sys.argv.index('--');mine,others=sys.argv[3:cut],sys.argv[cut+1:]
def dumper(live_bytes):
    for pretty in (None,1,2,4):
        dump=lambda v,pretty=pretty,end=live_bytes.endswith(b'\n'):(json.dumps(v,ensure_ascii=False,indent=pretty,separators=(',',':') if pretty is None else (',',': '))+('\n' if end else '')).encode()
        if dump(json.loads(live_bytes))==live_bytes:return dump
    sys.exit('formatting not reproducible')
def merge(base,ours,theirs,where):
    if ours==theirs or theirs==base:return ours
    if ours==base:return theirs
    if isinstance(base,dict) and isinstance(ours,dict) and isinstance(theirs,dict):
        keys=list(ours)+[k for k in theirs if k not in ours]
        missing=object()
        merged={k:merge(base.get(k,missing),ours.get(k,missing),theirs.get(k,missing),where+'/'+k) for k in keys}
        return {k:v for k,v in merged.items() if v is not missing}
    if isinstance(base,list) and isinstance(ours,list) and isinstance(theirs,list) and len(base)==len(ours)==len(theirs):
        return [merge(b,o,t,where+'/'+str(i)) for i,(b,o,t) in enumerate(zip(base,ours,theirs))]
    sys.exit('conflict at '+where)
results={}
for path in paths:
    live_bytes=open(path,'rb').read();dump=dumper(live_bytes);live=value=json.loads(live_bytes)
    for stage in mine:
        bases=json.load(open(stage+'/stage.json'))['bases']
        if path not in bases:continue
        assert bases[path]==hashlib.sha256(live_bytes).hexdigest(),'stale base in '+stage
        value=merge(live,value,json.load(open(stage+'/tree/'+path)),path.rsplit('/',2)[-2])
    results[path]=(live_bytes,dump(value))
work=tempfile.mkdtemp()
trimmed=[]
for stage in others:
    meta=json.load(open(stage+'/stage.json'))
    if any(path in meta['bases'] for path in paths):
        copy=os.path.join(work,os.path.basename(stage));shutil.copytree(stage,copy)
        for path in paths:
            if meta['bases'].pop(path,None) is not None:os.remove(copy+'/tree/'+path)
        json.dump(meta,open(copy+'/stage.json','w'),ensure_ascii=False);stage=copy
    trimmed.append(stage)
merger=os.path.join(os.path.dirname(os.path.abspath(__file__)),'cache-hits-merge-stages.py')
subprocess.run([sys.executable,'-I',merger,out,*trimmed],check=True)
meta=json.load(open(out+'/stage.json'))
for path,(live_bytes,merged) in results.items():
    meta['bases'][path]=hashlib.sha256(live_bytes).hexdigest()
    for side,data in (('tree',merged),('base',live_bytes)):
        if side=='tree' or os.path.isdir(out+'/base'):
            os.makedirs(os.path.dirname(out+'/'+side+'/'+path),exist_ok=True);open(out+'/'+side+'/'+path,'wb').write(data)
json.dump(meta,open(out+'/stage.json','w'),ensure_ascii=False,indent=1)
shutil.rmtree(work)
print(len(meta['bases']),'files in the stage')
