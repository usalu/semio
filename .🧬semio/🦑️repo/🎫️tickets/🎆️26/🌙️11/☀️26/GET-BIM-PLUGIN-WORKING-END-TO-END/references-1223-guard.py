import builtins,io,os,pathlib,runpy,sys
script=os.path.abspath(sys.argv[1]); sys.argv=[script]+sys.argv[2:]
real=io.open
class Sink(io.StringIO):
    def __init__(s,p,b): super().__init__(); s.p,s.b,s.buf2=p,b,[]
    def write(s,d): s.buf2.append(d); return len(d)
    def close(s):
        if s.buf2 is not None:
            new=(b"" if s.b else "").join(s.buf2); s.buf2=None
            old=None
            if os.path.exists(s.p):
                with real(s.p,"rb" if s.b else "r") as f: old=f.read()
            if old!=new:
                sys.stderr.write(f"WOULD-CHANGE {s.p}\n")
                with real(os.path.join(os.environ["OUT"],os.path.basename(s.p)+".%d"%abs(hash(s.p))),"wb" if s.b else "w") as f: f.write(new)
def guarded(file,mode="r",*a,**k):
    if isinstance(file,(str,os.PathLike)) and any(c in mode for c in "wax+") and "scratchpad" not in str(file) and "/var/folders" not in str(file):
        return Sink(os.fspath(file),"b" in mode)
    return real(file,mode,*a,**k)
builtins.open=io.open=guarded
sys.path.insert(0,os.path.dirname(script)); sys.path.append("/Users/ueli/Documents/semio/.cache/b/d/m/python/environments/workspace-4e0967347c06989d/lib/python3.14/site-packages"); sys.path.append("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host")
runpy.run_path(script,run_name="__main__")
