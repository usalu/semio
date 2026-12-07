"""🗜️ Transparently compress completed ticket executable witnesses while preserving their paths and bytes."""
from pathlib import Path
import hashlib,json,os,shutil,stat,subprocess,tempfile,time

g=Path(__file__).resolve().parent/'🗑️generated'
proof=g/'routes/packed-witnesses.jsonl'
now=time.time()
def facts(path):
    try: return path.lstat()
    except FileNotFoundError: return None
if "--verified-links" in __import__("sys").argv:
    candidates=[g/name for name in ("rc-link/repo","cx/libsemio_framework_repo_cli.rlib","rc3295/libsemio_framework_repo_cli.rlib","rc-link/libsemio_framework_repo_cli.rlib","rc3295/repo")]
else:
    candidates=sorted(set([*g.glob('*/repo'),*(g/'cs').glob('*/repo'),*[f for f in g.iterdir() if f.is_file() and not f.is_symlink()],*(g/'dash-lat').glob('*'),*(g/'accepted').glob('*/*'),*(g/'cs').glob('*/*/repo'),*(g/'control-case-release').glob('*/*'),*(g/'noisy').glob('cli/*')]),key=lambda p:getattr(facts(p),'st_mtime',0))
cargo_mode='--cargo' in __import__('sys').argv
tool_mode='--guest-tools' in __import__('sys').argv
if '--dashboard-witnesses' in __import__('sys').argv:
    candidates=[f for f in (g/'dash-lat').rglob('*') if f.is_file() and not f.is_symlink() and f.lstat().st_blocks*512>8*2**20]
if '--platform-witnesses' in __import__('sys').argv:
    names=('w279','dashboard-win-verified','dashboard-win-static','dashboard-win-pe','noisy','help-parity','help-custody','help-compiled','linux-guest')
    candidates=[p for name in names for p in (g/name).glob('*') if p.is_file() and not p.is_symlink()]
if tool_mode:
    roots=[g/'windows-link',g/'devcontainer-base',g/'linux-guest/build',g/'remote-cache-native']
    candidates=sorted((p for root in roots for p in root.rglob('*') if not p.is_symlink() and p.is_file() and p.stat().st_size>8*2**20),key=lambda p:-p.stat().st_size)
if "--proof-actors" in __import__("sys").argv:
    candidates=sorted(set([*g.glob("*/libsemio_framework_repo_cli.rlib"),*g.glob("*/repo"),*(g/"cs").rglob("*.rlib"),*(g/"cs").rglob("repo")]),key=lambda f:-f.lstat().st_blocks)
if "--frozen-programs" in __import__("sys").argv:
    families=("cs","actors","ps-7610","d","dl","cap-child-cross","linux-release","windows-release")
    candidates=sorted((p for name in families for p in (g/name).rglob("*") if p.is_file() and p.name in ("repo","repo.exe","semio","semio.exe")),key=lambda f:-f.lstat().st_blocks)
if "--retired-leaves" in __import__("sys").argv:
    families=("micromamba-verify","linux-installation-export","dry-worker","ix32537","session","roots-transport-check","queue-check","event-memory","event-history-final","compact-probe","arguments-final","dashboard-endpoint-envelope","inputs-public-stage","graph-byte-proof","graph","cas-status")
    candidates=sorted((p for n in families for p in (g/n).rglob("*") if p.is_file() and not p.is_symlink() and p.lstat().st_blocks*512>8*2**20),key=lambda f:-f.lstat().st_blocks)
if cargo_mode:
    import fcntl
    from contextlib import ExitStack
    profile=g/'entry/debug'
    locks=ExitStack()
    for path in sorted(profile.glob('.cargo*lock')):
        fd=locks.enter_context(path.open('rb'))
        fcntl.flock(fd,fcntl.LOCK_EX|fcntl.LOCK_NB)
    candidates=sorted((f for f in (profile/'deps').iterdir() if f.suffix in ('','.rlib')),key=lambda f:-f.lstat().st_size)
def stamp(s):
    return s.st_dev,s.st_ino,s.st_nlink,s.st_mode,s.st_uid,s.st_gid,s.st_size,s.st_mtime_ns,s.st_ctime_ns
def digest(p):
    h=hashlib.sha256()
    with p.open('rb') as f:
        for chunk in iter(lambda:f.read(1024*1024),b''): h.update(chunk)
    return h.hexdigest()
def names(p):
    return subprocess.check_output(['/usr/bin/xattr',p],text=True).splitlines()
def attributes(p):
    return {k:subprocess.check_output(['/usr/bin/xattr','-px',k,p]) for k in names(p) if k not in ('com.apple.decmpfs','com.apple.ResourceFork')}
for p in candidates:
    if shutil.disk_usage(g).free>=20*2**30: break
    s=facts(p)
    if s is None: continue
    if not stat.S_ISREG(s.st_mode) or p.resolve()!=p or s.st_nlink!=1 or s.st_flags or s.st_size<(2 if cargo_mode else 8)*2**20 or now-s.st_mtime<3600: continue
    with p.open('rb') as binary:
        magic=binary.read(4)
        if not (p.suffix=='.exe' and magic.startswith(b'MZ')) and magic not in (b'!<ar',b'\xcf\xfa\xed\xfe', b'\xfe\xed\xfa\xcf', b'\x7fELF', b'\xca\xfe\xba\xbe', b'\xca\xfe\xba\xbf') and p.suffix not in ('.log','.json','.nul','.txt'): continue
    if 'com.apple.ResourceFork' in names(p): continue
    with tempfile.TemporaryDirectory(prefix='.pack-',dir=g) as scratch:
        copy=Path(scratch)/'body'
        subprocess.run(['/usr/bin/ditto','--noclone','--hfsCompression',p,copy],check=True)
        a=copy.stat()
        if a.st_blocks>=s.st_blocks*.9: continue
        if (a.st_uid,a.st_gid,a.st_mode,a.st_size,a.st_mtime_ns)!=(s.st_uid,s.st_gid,s.st_mode,s.st_size,s.st_mtime_ns) or attributes(copy)!=attributes(p): continue
        h=digest(p)
        if digest(copy)!=h: raise ValueError(p)
        opened=subprocess.run(['/usr/sbin/lsof','-t','--',str(p)],capture_output=True,timeout=8)
        if opened.returncode!=1 or opened.stdout or opened.stderr or stamp(p.lstat())!=stamp(s): continue
        os.replace(copy,p)
        with proof.open('a') as f: print(json.dumps(dict(path=str(p.relative_to(g)),sha256=h,blocksBefore=s.st_blocks,blocksAfter=a.st_blocks,free=shutil.disk_usage(g).free)),file=f)
        print(p.parent.name,shutil.disk_usage(g).free//2**20,flush=True)
