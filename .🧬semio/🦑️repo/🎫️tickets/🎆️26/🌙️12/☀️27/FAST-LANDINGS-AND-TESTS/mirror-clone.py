"""🪞️ A mirror of the checkout in which the named folders are clones made in one call (links stay links) and everything else is linked, with the files of a stage laid over it; ends when a target would lie outside. Usage: mirror-clone.py <out> <stage tree> <folder>..."""
import sys
sys.exit("mirror-clone.py is closed since 30 December, 20:40: a clone of a whole folder blocks every other write of the volume and may have ended the sync of the hub twice. Use trial-mirror.py, which lays file by file.")
import ctypes,os,shutil,sys
C=ctypes.CDLL(None,use_errno=True)
def cloned(a,b):
    if C.clonefile(os.fsencode(a),os.fsencode(b),1):raise OSError(ctypes.get_errno(),"clonefile",b)
out,stage,*real=sys.argv[1:];R='/Users/ueli/Documents/semio/';anew=os.path.realpath(out).startswith(os.path.realpath(os.path.expanduser('~/.local/share/semio/bounded-mirrors'))+'/') and not os.path.islink(out)
if anew:shutil.rmtree(out,ignore_errors=True)
assert not os.path.exists(out);os.mkdir(out)
for n in os.listdir(R):os.symlink(R+n,out+'/'+n)
def opened(path):
    at=out
    for q in path.split('/') if path else []:
        at+='/'+q
        if os.path.islink(at):
            to=os.readlink(at);os.unlink(at);os.mkdir(at)
            for n in os.listdir(to):os.symlink(to+'/'+n,at+'/'+n)
        elif not os.path.isdir(at):os.mkdir(at)
for r in real:
    opened(os.path.dirname(r));t=out+'/'+r
    assert os.path.islink(t);os.unlink(t);cloned(R+r,t)
for d,_,fs in os.walk(stage):
    for f in fs:
        r=os.path.relpath(d+'/'+f,stage);opened(os.path.dirname(r));t=out+'/'+r
        if os.path.islink(t):os.unlink(t)
        assert os.path.realpath(t).startswith(os.path.realpath(out)+'/'),r
        shutil.copyfile(d+'/'+f,t)
