from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, as_completed
import base64, hashlib, json, os, re, subprocess, threading, uuid

root=Path.cwd(); ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
expected={}
for path,digest in re.findall(r'\| `([^`]+)` \| `([0-9a-f]{64})`',(ticket/'📝️held-back-unlocated.md').read_text()): expected.setdefault(path,set()).add(digest)
hosts=['g1-m01','g1-m02','g1-m04','g1-m06','g1-m07','g1-m08','g1-m11','g1-m12','g1-m13','g1-m14','g1-m15','g1-m16','g1-m20','g1-m21','g1-m22']
env=os.environ.copy(); env['PATH']='/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin'; env['SEMIO_LANGUAGE']='en'
def call(host,request):
    p=subprocess.run(['/usr/local/bin/repo','fleet','mesh','call',host,'lost','--input='+json.dumps(request,ensure_ascii=False,separators=(',',':')),'--json'],capture_output=True,text=True,timeout=60,env=env)
    if p.returncode: raise RuntimeError('exit '+str(p.returncode)+': '+p.stderr[-160:])
    value=json.loads(p.stdout[p.stdout.find('{'):])
    if not value.get('ok'): raise RuntimeError('peer refused')
    return value['result']
def list_peer(host):
    entries=[]; cursor=''; pages=0
    try:
        for _ in range(100):
            value=call(host,{'op':'entries','limit':200,'after':cursor}); pages+=1
            if value.get('error'): raise RuntimeError('listing: '+value['error'])
            entries.extend(x['entry'] for x in value.get('rows',[]) if x.get('kind')=='d')
            nxt=value.get('next')
            if not nxt: return host,entries,pages,None
            if nxt<=cursor: raise ValueError('cursor did not advance')
            cursor=nxt
        return host,entries,pages,'page limit'
    except Exception as error: return host,entries,pages,type(error).__name__+': '+str(error)
with ThreadPoolExecutor(max_workers=3) as pool:
    listings=[]
    for result in as_completed([pool.submit(list_peer,h) for h in hosts]):
        row=result.result(); listings.append(row); print(row[0],'listed',len(row[1]),'directories; pages',row[2],'error',row[3],flush=True)
lock=threading.Lock(); backup=None; saved=[]
def save(host,row,data,digest):
    global backup
    with lock:
        if backup is None:
            base=Path.home()/'Library/Application Support/semio/recovery'; backup=base/('g1-m18-peer-legacy-'+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
        target=backup/digest
        if not target.exists():
            with target.open('xb') as f: os.fchmod(f.fileno(),0o600); f.write(data); f.flush(); os.fsync(f.fileno())
        if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError('local backup mismatch')
        item={'host':host,'entry':row['entry'],'path':row['path'],'sha256':digest,'bytes':len(data)}
        with (backup/'manifest.jsonl').open('a') as f: os.fchmod(f.fileno(),0o600); f.write(json.dumps(item,ensure_ascii=False)+'\n'); f.flush(); os.fsync(f.fileno())
        for directory in (backup,backup.parent):
            fd=os.open(directory,os.O_RDONLY)
            try: os.fsync(fd)
            finally: os.close(fd)
        saved.append(item)
def scan(row):
    host,entries,pages,listing_error=row; issues=[]; checked=0; mismatched=0; found=0
    pending=[{'entry':entry,'path':path} for entry in entries for path in expected]
    try:
        batch=0
        while pending:
            batch+=1; batch_items=pending[:200]; pending=pending[200:]
            response=call(host,{'op':'fetch','files':batch_items})
            if response.get('error'): raise RuntimeError('fetch: '+response['error'])
            rest=response.get('rest',[])
            if len(rest)>=len(batch_items) and not response.get('rows'): raise ValueError('fetch made no progress')
            pending=rest+pending
            for result in response.get('rows',[]):
                error=result.get('error')
                if error:
                    if error not in ('missing','not-file','not-directory'): issues.append(result.get('entry','')+':'+result.get('path','')+':'+error)
                    continue
                data=base64.b64decode(result['base64'],validate=True); digest=hashlib.sha256(data).hexdigest(); checked+=1
                if digest!=result.get('sha256') or len(data)!=result.get('bytes'): issues.append(result['entry']+':digest mismatch'); continue
                if digest in expected.get(result['path'],set()): save(host,result,data,digest); found+=1
                else: mismatched+=1
            if batch%10==0: print(host,'processed',batch,'batches; remaining',len(pending),flush=True)
        return host,len(entries),pages,checked,mismatched,found,issues,listing_error
    except Exception as error: return host,len(entries),pages,checked,mismatched,found,issues+[type(error).__name__+': '+str(error)],listing_error
out=[]
with ThreadPoolExecutor(max_workers=3) as pool:
    for result in as_completed([pool.submit(scan,row) for row in sorted(listings,key=lambda r:len(r[1]))]):
        row=result.result(); out.append(row); print(row[0],'completed; files',row[3],'exact',row[5],'issues',len(row[6]),flush=True)
report=['# Batched Peer Legacy Lost-Area Audit','','Read-only exact-path fetches against listed legacy directories. The peer gate did not follow links and imposed its file and total byte bounds. Peers that refused, listing limits, read errors, and changes during the scan limit coverage; absence is not proof of loss. No peer worktree was changed.','','| Peer | Pages | Directories | Files read | Different hashes | Exact copies | Issues |','| --- | ---: | ---: | ---: | ---: | ---: | ---: |']
for host,count,pages,checked,different,found,issues,listing_error in sorted(out):
    report.append(f'| `{host}` | {pages} | {count} | {checked} | {different} | {found} | {len(issues)+(listing_error is not None)} |')
report.extend(['',f'Verified exact copies saved: {len(saved)}. Backup: `{backup}`.'])
for item in saved: report.append(f'- `{item["sha256"]}` from `{item["host"]}` / `{item["entry"]}` / `{item["path"]}`')
for host,count,pages,checked,different,found,issues,listing_error in sorted(out):
    if listing_error: report.append(f'- `{host}` listing: `{listing_error}`')
    for issue in issues[:30]: report.append(f'- `{host}`: `{issue}`')
(ticket/'📝️peer-legacy-batched.md').write_text('\n'.join(report)+'\n')
print('Completed; exact copies saved',len(saved),'backup',backup,flush=True)
