"""🪞️ A mirror of the checkout in which the named folders are real copies and everything else is linked, with the files of a stage laid over it; ends when a target would lie outside. Usage: mirror2.py <out> <stage tree> <folder>..."""
import os,shutil,sys
out,stage,*real=sys.argv[1:];R='/Users/ueli/Documents/semio/';assert not os.path.exists(out);os.mkdir(out)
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
    assert os.path.islink(t);os.unlink(t);shutil.copytree(R+r,t,symlinks=True)
for d,_,fs in os.walk(stage):
    for f in fs:
        r=os.path.relpath(d+'/'+f,stage);opened(os.path.dirname(r));t=out+'/'+r
        if os.path.islink(t):os.unlink(t)
        assert os.path.realpath(t).startswith(os.path.realpath(out)+'/'),r
        shutil.copyfile(d+'/'+f,t)
