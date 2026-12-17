import json,os,sys
from pathlib import Path
root=Path(__file__).resolve().parent/'🗑️generated'
if sys.argv[1]=='retry':
    record=json.loads((root/(sys.argv[2]+'.json')).read_text())
    os.chdir(record['cwd'])
    os.environ.update(record['cargo'])
    args=record['args']
else:
    args=sys.argv[1:]
    import tempfile
    saved=Path(tempfile.mkdtemp(dir=root,prefix='link-'))
    replay=[]
    for arg in args:
        if arg.startswith("dependency="):
            for source in Path(arg.partition("=")[2]).iterdir():
                if source.suffix not in {'.rlib','.rmeta','.dylib','.so','.dll','.lib'}:
                    continue
                dest=saved/source.name
                if len(str(dest))>256:
                    raise ValueError(dest)
                if not dest.exists():
                    os.link(source,dest)
                elif not source.samefile(dest):
                    raise ValueError(dest)
            replay.pop()
        elif replay and replay[-1]=='--extern':
            name,_,path=arg.partition('=')
            replay.append(name+'='+str(saved/Path(path).name))
        elif replay and replay[-1]=='--out-dir':
            replay.append(str(saved))
        else:
            replay.append(arg)
    replay.extend(['-L','dependency='+str(saved)])
    record=dict(args=replay,cwd=os.getcwd(),cargo={k:v for k,v in os.environ.items() if k.startswith(('CARGO_PKG_','CARGO_MANIFEST_','CARGO_CRATE_'))})
    (root/(args[2]+'.json')).write_text(json.dumps(record))
with (root/'link.lock').open('a') as lock:
    if os.name=='posix':
        import fcntl
        fcntl.flock(lock,fcntl.LOCK_EX)
    os.set_inheritable(lock.fileno(),True)
    os.execvp(args[0],args)
