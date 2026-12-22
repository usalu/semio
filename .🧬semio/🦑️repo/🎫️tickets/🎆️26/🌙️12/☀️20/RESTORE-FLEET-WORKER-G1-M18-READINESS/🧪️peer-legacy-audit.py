from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, as_completed
import base64, hashlib, json, os, re, subprocess, uuid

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
def scan(host):
    entries=[]; candidates=[]; issues=[]; cursor=''; pages=0; truncated=0
    try:
        for page in range(50):
            value=call(host,{'op':'entries','limit':200,'after':cursor}); pages+=1
            if value.get('error'): raise RuntimeError('listing: '+value['error'])
            entries.extend(x['entry'] for x in value.get('rows',[]) if x.get('kind')=='d')
            nxt=value.get('next')
            if not nxt: break
            if nxt<=cursor: raise ValueError('cursor did not advance')
            cursor=nxt
        else: issues.append('page limit')
        for n,entry in enumerate(entries):
            if n and n%20==0: print(host,"inspected",n,"of",len(entries),"directories",flush=True)
            if n>=500: issues.append('tree limit'); break
            value=call(host,{'op':'tree','entry':entry})
            if value.get('error'): issues.append(entry+':'+value['error']); continue
            if value.get('truncated'): truncated+=1
            for row in value.get('rows',[]):
                if row.get('kind')=='f' and row.get('path') in expected: candidates.append((entry,row['path']))
        return host,pages,len(entries),truncated,candidates,issues
    except Exception as error: return host,pages,len(entries),truncated,candidates,issues+[type(error).__name__+': '+str(error)]
out=[]
with ThreadPoolExecutor(max_workers=3) as pool:
    for result in as_completed([pool.submit(scan,h) for h in hosts]):
        item=result.result(); out.append(item); print(item[0],'pages',item[1],'directories',item[2],'candidates',len(item[4]),'issues',len(item[5]),flush=True)
backup=None; saved=[]; reviewed=[]; failures=[]
for host,pages,count,truncated,candidates,issues in out:
    for entry,path in candidates:
        try:
            value=call(host,{'op':'fetch','files':[{'entry':entry,'path':path}]})
            if value.get('rest') or len(value.get('rows',[]))!=1 or value['rows'][0].get('error'): raise ValueError('peer did not return a whole file')
            row=value['rows'][0]; data=base64.b64decode(row['base64'],validate=True); digest=hashlib.sha256(data).hexdigest()
            if digest!=row.get('sha256') or len(data)!=row.get('bytes'): raise ValueError('peer digest mismatch')
            reviewed.append((host,entry,path,digest))
            if digest not in expected[path]: continue
            if backup is None:
                base=Path.home()/'Library/Application Support/semio/recovery'; backup=base/('g1-m18-peer-legacy-'+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
            target=backup/digest
            if not target.exists():
                with target.open('xb') as f: os.fchmod(f.fileno(),0o600); f.write(data); f.flush(); os.fsync(f.fileno())
            if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError('backup mismatch')
            saved.append((host,entry,path,digest,len(data)))
        except Exception as error: failures.append((host,entry,path,type(error).__name__+': '+str(error)))
if backup is not None:
    with (backup/'manifest.json').open('x') as f: os.fchmod(f.fileno(),0o600); json.dump({'version':1,'records':saved},f,ensure_ascii=False); f.flush(); os.fsync(f.fileno())
    for directory in (backup,backup.parent):
        fd=os.open(directory,os.O_RDONLY)
        try: os.fsync(fd)
        finally: os.close(fd)
report=['# Peer Legacy Lost-Area Audit','','Read-only mesh listing of older lost-area directories and exact target paths. Each tree is bounded by the peer gate; truncated trees, inaccessible peers, races and unlisted locations limit coverage. No peer files were changed.','','| Peer | Pages | Directories | Truncated trees | Candidates | Issues |','| --- | ---: | ---: | ---: | ---: | ---: |']
for host,pages,count,truncated,candidates,issues in sorted(out): report.append(f'| `{host}` | {pages} | {count} | {truncated} | {len(candidates)} | {len(issues)} |')
report.extend(['',f'Files checked: {len(reviewed)}; exact revisions saved: {len(saved)}; fetch failures: {len(failures)}. Backup: `{backup}`.'])
for host,entry,path,digest,size in saved: report.append(f'- `{digest}` ({size} bytes), `{host}` / `{entry}` / `{path}`')
for host,entry,path,error in failures: report.append(f'- Fetch failed: `{host}` / `{entry}` / `{path}`: `{error}`')
for host,pages,count,truncated,candidates,issues in sorted(out):
    for issue in issues[:20]: report.append(f'- Listing issue: `{host}` — `{issue}`')
(ticket/'📝️peer-legacy-audit.md').write_text('\n'.join(report)+'\n')
print('Completed; candidates',len(reviewed),'exact saved',len(saved),'fetch errors',len(failures),flush=True)
