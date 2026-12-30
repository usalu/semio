"""📨 Prepare an unsigned, local-only diagnostic from pinned held evidence."""
import hashlib
import json
import os
from pathlib import Path
import signal
import stat
import subprocess
import time

TICKET=Path(__file__).parent
ROOT=TICKET.parents[6]
VAULT=Path.home()/'.local/share/semio/replica-recovery'
EXTRACTION='0fb33147fca5b40fcbd5b6ee172549e8d6cba51d153b2db329393169e78da349'
INDEX='a0678d9b43b83a00eba0799cd0db4b4f96d2516c581201dc51b85549846cff72'
MARKER='245e95ff89821e0b32d518e0f872e295a5ad441d6d84a2d440c8ed7b2df4d5a0'
HEAD='279ae040a52761a317dcb45ba4fb1e813c42a6c63272fb77250d404fafb005bb'
PROTECTED='a7735bd2a0ad02646eea529c08418d1d1b0a6f2cbb7250789be27c3b399856f3'
CONTENT='dd8238a04cad0bb5abe91400e3fd2dbb80f9ebbb1a7f3d51b7424a66edc65d55'
CHECKPOINT='4c64d03871d4753dd08f2cd143a293a618bf399cd5f7e7fb758fc9e2ad882ec6'
PAYLOAD='12f0d95b1c9e20f2cb59fbc4cbdd33b8f4c2941c79141e99b7cf01c5b6ed6924'
ROSTER={f'g1-m{i:02}' for i in range(1,23)}|{'g1-server'}
OUTPUT='g1-m12-unsigned-cut-request-20261227-1117.json'

def ident(x):
    """🪪 Compare stable named inode evidence."""
    return x.st_dev,x.st_ino,x.st_mode,x.st_size,x.st_mtime_ns,x.st_ctime_ns

def read(path,maximum,retain=True):
    """🔎 Hash a bounded no-follow regular file and optionally return its bytes."""
    first=path.lstat()
    if not stat.S_ISREG(first.st_mode) or first.st_size>maximum: raise ValueError('file type or size')
    fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK)
    try:
        if ident(os.fstat(fd))!=ident(first): raise ValueError('open changed')
        remaining=first.st_size; h=hashlib.sha256(); chunks=[]
        while remaining:
            data=os.read(fd,min(1024*1024,remaining))
            if not data: raise ValueError('short read')
            remaining-=len(data); h.update(data)
            if retain: chunks.append(data)
        if ident(os.fstat(fd))!=ident(first) or ident(path.lstat())!=ident(first): raise ValueError('read changed')
        return h.hexdigest(),b''.join(chunks),ident(first)
    finally: os.close(fd)

def fixed(path,limit,digest):
    """📌 Require exact previously verified bytes."""
    actual,data,info=read(path,limit)
    if actual!=digest: raise ValueError('pinned digest changed')
    return data,info

def sidecars():
    """🫀 Capture one bounded observation of the running local owner."""
    for attempt in range(3):
        try:
            lock_sha,raw,_=read(ROOT/'.cache/f/daemon.lock',4096); lock=json.loads(raw)
            _,raw,_=read(ROOT/'.cache/f/boot/beat.json',16384); beat=json.loads(raw)
            _,raw,_=read(ROOT/'.cache/f/health.json',65536); health=json.loads(raw)
            now=int(time.time()*1000)
            if lock.get('originId')!='g1-m12' or lock.get('hb') is not True or lock.get('pid')!=8288 or lock.get('startMs')!=1798341620867 or lock.get('bootMs')!=1798212788608: raise ValueError('owner changed')
            if any(beat.get(k)!=lock.get(k) for k in ('pid','startMs','bootMs')) or beat.get('step')!='sync-paused' or health.get('pid')!=lock['pid'] or health.get('trust',{}).get('verifiedMs') is not None: raise ValueError('owner not paused')
            if health.get('code')!='b26c691e4a7d6837a0bfe7c6affabea344ddcac3fc9722e4837090c71f82d60e' or health.get('store')!='ok': raise ValueError('health changed')
            for value in (beat.get('wallMs'),health.get('wallMs')):
                if type(value) is not int or not 0<=now-value<=45000: raise ValueError('stale health')
            os.kill(lock['pid'],0)
            return lock_sha,lock,beat,health
        except (OSError,ValueError,json.JSONDecodeError):
            if attempt==2: raise

def make():
    """🛑 Build a request only; never sign, send, or mutate live state."""
    if Path.cwd()!=ROOT: raise ValueError('unexpected root')
    signal.signal(signal.SIGALRM,lambda *_: (_ for _ in ()).throw(TimeoutError('wall budget'))); signal.alarm(25)
    archived=VAULT/'g1-m12-20261227-checkpoint-8997-4c64d03871d4753d'
    checkpoint=(ROOT/'.cache/f/state.ckp').lstat(); wal=(ROOT/'.cache/f/state.wal').lstat()
    if not stat.S_ISREG(checkpoint.st_mode) or checkpoint.st_size!=270857967 or not stat.S_ISREG(wal.st_mode) or wal.st_size!=0 or (archived/'state.ckp').stat().st_size!=270857967 or (archived/'state.wal').stat().st_size!=0: raise ValueError('checkpoint custody')
    extraction,_=fixed(TICKET/'🗑️generated/checkpoint-42.json',1024*1024,EXTRACTION)
    observation=json.loads(extraction)['observation']; saved=observation['checkpoint']; starts=observation['cursors']
    if saved['generation']!=8997 or saved['queue']!=42324 or saved['payload_sha256']!=PAYLOAD or not observation['wal']['unchanged'] or set(starts)!=ROSTER: raise ValueError('held extraction')
    cp_sig=saved['signature']; wal_sig=observation['wal']['after']
    if any(getattr(checkpoint,'st_'+key)!=cp_sig[key] for key in ('dev','ino','size','mtime_ns','ctime_ns')) or any(getattr(wal,'st_'+key)!=wal_sig[key] for key in ('dev','ino','size','mtime_ns','ctime_ns')): raise ValueError('held state changed')
    protected,_=fixed(VAULT/'protected-receive-paths-2545.json',1024*1024,PROTECTED)
    if len(json.loads(protected))!=2545: raise ValueError('protected count')
    content,_=fixed(VAULT/'held-queue-8997-verified-content.json',4*1024*1024,CONTENT)
    receipt=json.loads(content)
    if receipt.get('checkpointGeneration')!=8997 or receipt.get('checkpointSha256')!=CHECKPOINT or len(receipt.get('entries',[]))!=40397: raise ValueError('content receipt')
    prior_path=Path.home()/'Library/Caches/semio/state/3f08bbea/f/runs/20261227T111026747Z-77389-3ltaop/output.log'
    prior,_=fixed(prior_path,16384,'bcf6df3fa44d8782478159e715a3c67e5088bc7ebd1d37c72ab55883f65f8d51')
    prior_lines={line.split(' ',1)[0]:line.split(' ',1)[1] for line in prior.decode().splitlines() if line.startswith(('.cache/f/daemon.lock ','.cache/f/boot/beat.json ','.cache/f/health.json '))}
    if len(prior_lines)!=3: raise ValueError('prior owner observation')
    prior_lock=json.loads(prior_lines['.cache/f/daemon.lock']); prior_beat=json.loads(prior_lines['.cache/f/boot/beat.json']); prior_health=json.loads(prior_lines['.cache/f/health.json'])
    owner_before=sidecars()
    if any(prior_lock.get(key)!=owner_before[1].get(key) for key in ('pid','startMs','bootMs','originId')) or prior_beat.get('pid')!=prior_lock['pid'] or prior_health.get('pid')!=prior_lock['pid'] or prior_health.get('code')!=owner_before[3]['code'] or not prior_beat['wallMs']<owner_before[2]['wallMs'] or not prior_health['wallMs']<owner_before[3]['wallMs']: raise ValueError('owner history changed')
    _,sync_before,_=read(ROOT/'.cache/f/sync.json',4096)
    if json.loads(sync_before)!={'version':1,'enabled':False,'intent':'deliberate'}: raise ValueError('hold changed')
    telemetry_sha,raw,_=read(ROOT/'.cache/f/replica-cut.json',65536); telemetry=json.loads(raw)
    if telemetry.get('origin')!='g1-m12' or telemetry.get('cursors')!=starts: raise ValueError('cursor telemetry')
    marker_data,marker_info=fixed(ROOT/'.cache/f/boot/rebaseline.json',4096,MARKER)
    head_data,head_info=fixed(Path('/Volumes/semio-store/v1/origins/g1-m12/head.json'),4096,HEAD)
    index_sha,_,index_info=read(ROOT/'.git/index',128*1024*1024,False)
    if index_sha!=INDEX: raise ValueError('index changed')
    owner_after=sidecars()
    if owner_before[0]!=owner_after[0] or owner_before[2]['wallMs']>owner_after[2]['wallMs'] or owner_before[3]['wallMs']>owner_after[3]['wallMs']: raise ValueError('continuity changed')
    sync_sha,sync_after,_=read(ROOT/'.cache/f/sync.json',4096)
    if sync_after!=sync_before: raise ValueError('hold changed')
    _,marker_end=fixed(ROOT/'.cache/f/boot/rebaseline.json',4096,MARKER)
    _,head_end=fixed(Path('/Volumes/semio-store/v1/origins/g1-m12/head.json'),4096,HEAD)
    if marker_end!=marker_info or head_end!=head_info or ident((ROOT/'.git/index').lstat())!=index_info or ident((ROOT/'.cache/f/state.ckp').lstat())!=ident(checkpoint) or ident((ROOT/'.cache/f/state.wal').lstat())!=ident(wal): raise ValueError('source changed')
    _,later,_=read(ROOT/'.cache/f/replica-cut.json',65536); later=json.loads(later)
    if later.get('cursors')!=starts or later.get('origin')!='g1-m12': raise ValueError('cursor changed')
    lock_sha,lock,beat,health=owner_before
    packet={'purpose':'g1-m12-unsigned-cut-request-evidence-v1','version':1,'requester':'g1-m12','issuerRequested':'g1-server','authorization':'none','signature':None,'m09Disposition':'required','observedAtMs':int(time.time()*1000),
     'held':{'generation':8997,'checkpointSha256':CHECKPOINT,'payloadSha256':PAYLOAD,'extractionSha256':EXTRACTION,'queuedRows':42324,'walBytes':0,'starts':starts},
     'local':{'indexSha256':index_sha,'markerSha256':MARKER,'marker':json.loads(marker_data),'publishedHeadSha256':HEAD,'publishedHead':json.loads(head_data),'syncSha256':sync_sha,'sync':json.loads(sync_after),'cursorTelemetry':{'sha256':telemetry_sha,'wallMs':telemetry['wallMs']},
      'owner':{'pid':lock['pid'],'startMs':lock['startMs'],'bootMs':lock['bootMs'],'lockSha256':lock_sha,'beatBeforeWallMs':beat['wallMs'],'beatAfterWallMs':owner_after[2]['wallMs'],'healthBeforeWallMs':health['wallMs'],'healthAfterWallMs':owner_after[3]['wallMs'],'healthCode':health['code'],'osPidObserved':True,'sourceVerification':'unverified','identityProof':'sidecar-observation-only','previousRun':'20261227T111026747Z-77389-3ltaop','previousOutputSha256':'bcf6df3fa44d8782478159e715a3c67e5088bc7ebd1d37c72ab55883f65f8d51','previousBeatWallMs':prior_beat['wallMs'],'previousHealthWallMs':prior_health['wallMs']}},
     'receipts':{'protectedCount':2545,'protectedSha256':PROTECTED,'contentSha256':CONTENT}}
    data=(json.dumps(packet,ensure_ascii=False,separators=(',',':'))+'\n').encode()
    check=subprocess.run(['repo','tools','exec','--light','node','--',str(TICKET/'unsigned-cut-request-check.cjs')],input=data,stdout=subprocess.PIPE,stderr=subprocess.PIPE,timeout=10)
    if check.returncode: raise ValueError('schema or neutral fixture validation')
    if read(ROOT/'.cache/f/sync.json',4096)[1]!=sync_before or fixed(ROOT/'.cache/f/boot/rebaseline.json',4096,MARKER)[1]!=marker_info or ident((ROOT/'.git/index').lstat())!=index_info: raise ValueError('final hold changed')
    vault=os.open(VAULT,os.O_RDONLY|os.O_DIRECTORY|os.O_NOFOLLOW)
    try:
        info=os.fstat(vault)
        if info.st_uid!=os.getuid() or info.st_mode&0o077: raise ValueError('vault permissions')
        fd=os.open(OUTPUT,os.O_WRONLY|os.O_CREAT|os.O_EXCL|os.O_NOFOLLOW,0o600,dir_fd=vault)
        with os.fdopen(fd,'wb') as out: out.write(data); out.flush(); os.fsync(out.fileno())
        os.fsync(vault)
    finally: os.close(vault)
    signal.alarm(0)
    print(json.dumps({'path':str(VAULT/OUTPUT),'sha256':hashlib.sha256(data).hexdigest(),'bytes':len(data),'starts':len(starts),'issuer':'g1-server','authorization':'none'}))

if __name__=='__main__': make()
