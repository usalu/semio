"""🧹 Reclaim rebuildable ticket-only increments under Cargo's profile lock."""
import fcntl,json,os,shutil,subprocess,sys,time
from contextlib import ExitStack
from pathlib import Path
g=Path(__file__).resolve().parent/'🗑️generated'
goal=(int(sys.argv[1]) if len(sys.argv)>1 else 6)*1024**3
profiles = sorted(p.parent for p in (g/'entry').glob('*/debug/incremental') if not p.is_symlink() and p.is_dir())
for profile in [*profiles, g/'entry/debug']:
    if shutil.disk_usage(g).free>=goal:break
    if not profile.is_dir() or profile.resolve()!=profile:continue
    with ExitStack() as guards:
        try:
            for name in ('.cargo-artifact-lock','.cargo-build-lock','.cargo-lock'):
                guard=profile/name
                if not guard.exists() and name!='.cargo-lock':continue
                lock=guards.enter_context(guard.open('r+b'))
                fcntl.flock(lock,fcntl.LOCK_EX|fcntl.LOCK_NB)
        except (BlockingIOError,FileNotFoundError):
            print('busy',profile,flush=True);continue
        inc=profile/'incremental'
        check=subprocess.run(['/usr/sbin/lsof','+D',str(inc)],capture_output=True)
        if check.returncode!=1 or check.stdout or check.stderr:
            print('open or uncertain',profile,flush=True);continue
        before=shutil.disk_usage(g).free
        rows=[]
        for folder in inc.iterdir():
            if not folder.is_dir() or folder.is_symlink() or any(folder.rglob("*-working")):continue
            files=[f.stat() for f in folder.rglob('*') if f.is_file()]
            rows.append((max((f.st_mtime for f in files),default=folder.stat().st_mtime),sum(f.st_blocks*512 for f in files),folder))
        removed=[]
        for timestamp,size,folder in sorted(rows):
            if shutil.disk_usage(g).free>=goal:break
            shutil.rmtree(folder);removed.append(dict(name=folder.name,bytes=size,lastWrite=timestamp))
        receipt=dict(profile=str(profile),removed=removed,freeBefore=before,freeAfter=shutil.disk_usage(g).free)
        (g/'routes'/f'increment-recovery-{time.time_ns()}.json').write_text(json.dumps(receipt))
        print('retired',len(removed),'allocated',sum(x['bytes'] for x in removed),'free',receipt['freeAfter'],flush=True)
