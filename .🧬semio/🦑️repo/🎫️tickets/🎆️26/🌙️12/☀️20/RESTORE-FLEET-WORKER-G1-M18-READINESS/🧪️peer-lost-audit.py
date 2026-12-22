from pathlib import Path
from concurrent.futures import ThreadPoolExecutor, as_completed
import base64, hashlib, json, os, re, subprocess, uuid

root=Path.cwd()
ticket=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/RESTORE-FLEET-WORKER-G1-M18-READINESS'
expected=dict((digest,path) for path,digest in re.findall(r'\| `([^`]+)` \| `([0-9a-f]{64})`',(ticket/'📝️held-back-unlocated.md').read_text()))
hosts=['g1-m01','g1-m02','g1-m03','g1-m04','g1-m06','g1-m07','g1-m08','g1-m10','g1-m11','g1-m12','g1-m13','g1-m14','g1-m15','g1-m16','g1-m17','g1-m20','g1-m21','g1-m22']
env=os.environ.copy(); env['PATH']='/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin'; env['SEMIO_LANGUAGE']='en'
def call(host,request):
    result=subprocess.run(['/usr/local/bin/repo','fleet','mesh','call',host,'lost','--input='+json.dumps(request,ensure_ascii=False,separators=(',',':')),'--json'],capture_output=True,text=True,timeout=60,env=env)
    if result.returncode: raise RuntimeError('exit '+str(result.returncode)+': '+result.stderr[-200:])
    begin=result.stdout.find('{')
    if begin<0: raise ValueError('no JSON response')
    value=json.loads(result.stdout[begin:])
    if not value.get('ok'): raise RuntimeError('peer refused: '+str(value.get('notice',{}).get('key','unknown')))
    return value['result']
def scan(host):
    cursor=''; rows=[]; errors=[]
    try:
        for page in range(50):
            value=call(host,{'op':'list','limit':200,'after':cursor})
            if value.get('error'): raise RuntimeError('listing: '+value['error'])
            for row in value.get('rows',[]):
                if row.get('error'): errors.append(row['round']+':'+row['error'])
                if row.get('sha256') in expected: rows.append(row)
            nxt=value.get('next')
            if not nxt: return host,rows,errors,page+1,True
            if nxt<=cursor: raise ValueError('cursor did not advance')
            cursor=nxt
        return host,rows,errors,50,False
    except Exception as error:
        return host,rows,errors+[type(error).__name__+': '+str(error)],0,False
out=[]
with ThreadPoolExecutor(max_workers=3) as pool:
    futures=[pool.submit(scan,h) for h in hosts]
    for future in as_completed(futures):
        item=future.result(); out.append(item)
        print(item[0], 'pages',item[3], 'matches',len(item[1]), 'complete',item[4], 'errors',len(item[2]),flush=True)
backup=None; saved=[]; fetch_errors=[]
for host,rows,errors,pages,complete in out:
    for row in rows:
        try:
            answer=call(host,{'op':'read','rounds':[row['round']]})
            if answer.get('rest') or len(answer.get('rows',[]))!=1: raise ValueError('incomplete read')
            item=answer['rows'][0]
            if item.get('error') or not item.get('verified'): raise ValueError('unverified peer file')
            data=base64.b64decode(item['base64'],validate=True)
            digest=hashlib.sha256(data).hexdigest()
            if digest!=row['sha256'] or digest!=item.get('sha256') or len(data)!=item.get('bytes'): raise ValueError('bytes do not match peer record')
            if backup is None:
                base=Path.home()/'Library/Application Support/semio/recovery'
                backup=base/('g1-m18-peer-lost-'+uuid.uuid4().hex[:12]); backup.mkdir(mode=0o700)
            target=backup/digest
            if not target.exists():
                with target.open('xb') as file:
                    os.fchmod(file.fileno(),0o600); file.write(data); file.flush(); os.fsync(file.fileno())
            if hashlib.sha256(target.read_bytes()).hexdigest()!=digest: raise ValueError('local backup mismatch')
            saved.append((host,row['round'],row.get('path'),expected[digest],digest,len(data)))
        except Exception as error: fetch_errors.append((host,row['round'],type(error).__name__+': '+str(error)))
if backup is not None:
    with (backup/'manifest.json').open('x') as file:
        os.fchmod(file.fileno(),0o600); json.dump({'version':1,'records':saved},file,ensure_ascii=False); file.flush(); os.fsync(file.fileno())
    for directory in (backup,backup.parent):
        fd=os.open(directory,os.O_RDONLY)
        try: os.fsync(fd)
        finally: os.close(fd)
report=['# Peer Lost-Round Audit','','Read-only mesh listing of rounds on reachable peers, compared with the historical held-back digests. Listings are live, bounded to 50 pages per peer, and cannot prove that absent content is lost. No peer data or worktree file was changed.','', '| Peer | Pages | Complete | Matches | Errors |','| --- | ---: | --- | ---: | --- |']
for host,rows,errors,pages,complete in sorted(out): report.append(f'| `{host}` | {pages} | {complete} | {len(rows)} | {len(errors)} |')
report.extend(['',f'Verified copies saved: {len(saved)}. Backup: `{backup}`.' if backup else 'No exact digest matches were saved.'])
for host,round_,remote,wanted,digest,size in saved: report.append(f'- `{digest}` ({size} bytes), `{host}` round `{round_}`; peer path `{remote}`, expected path `{wanted}`.')
for host,round_,error in fetch_errors: report.append(f'- Fetch failed: `{host}` `{round_}` — `{error}`.')
for host,rows,errors,pages,complete in sorted(out):
    for error in errors[:20]: report.append(f'- Listing issue: `{host}` — `{error}`.')
(ticket/'📝️peer-lost-audit.md').write_text('\n'.join(report)+'\n')
print('Completed: matches',sum(len(x[1]) for x in out),'verified',len(saved),'fetch errors',len(fetch_errors),flush=True)
