"""🗑️ Retire reproducible cross-compiler libraries after qualification, keeping executable witnesses."""
from contextlib import ExitStack
from pathlib import Path
import fcntl,json,shutil

generated=Path(__file__).resolve().parent/'🗑️generated'
entry=generated/'entry'
profiles=sorted(set(entry.glob('*/debug/deps'))|set(entry.glob('sealed/*/**/debug/deps')))
before=shutil.disk_usage(generated).free
removed={}
with ExitStack() as locks:
    paths=set((entry/'debug').glob('.cargo*lock'))
    for deps in profiles:
        paths.update(deps.parent.glob('.cargo*lock'))
        if 'sealed' in deps.parts:
            paths.update((deps.parents[deps.parts[::-1].index('sealed')-2]/'debug').glob('.cargo*lock'))
    for path in sorted(paths):
        assert path.resolve()==path
        handle=locks.enter_context(path.open('rb'))
        fcntl.flock(handle,fcntl.LOCK_EX|fcntl.LOCK_NB)
    for deps in profiles:
        count=0
        for p in deps.iterdir():
            if p.suffix in {'.rlib','.rmeta','.o'} and p.is_file() and p.resolve()==p:
                p.unlink()
                count+=1
        removed[str(deps.relative_to(entry))]=count
bad=generated/'checkpoint-cargo-layout-before-correction'
if bad.exists():
    assert bad.resolve()==bad and [p.name for p in bad.iterdir()]==['b'] and (bad/'b/r/m/u/l/d/b').is_dir()
    shutil.rmtree(bad)
print(json.dumps(dict(before=before,after=shutil.disk_usage(generated).free,files=removed)))
