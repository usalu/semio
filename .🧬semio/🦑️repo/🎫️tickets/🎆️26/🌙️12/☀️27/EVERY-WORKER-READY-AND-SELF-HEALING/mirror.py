import os,shutil,sys
out,stage,real,skipmain=sys.argv[1:5];R='/Users/ueli/Documents/semio/';assert not os.path.exists(out)
def walk(rel,parts):
    os.makedirs(out+'/'+rel,exist_ok=True)
    for n in os.listdir(R+rel):
        if parts and n==parts[0]: continue
        os.symlink(R+(rel+'/' if rel else '')+n,out+'/'+(rel+'/' if rel else '')+n)
    if len(parts)==1: shutil.copytree(R+(rel+'/' if rel else '')+parts[0],out+'/'+(rel+'/' if rel else '')+parts[0],symlinks=True)
    else: walk((rel+'/' if rel else '')+parts[0],parts[1:])
walk('',real.split('/'))
for d,_,fs in os.walk(stage):
    for f in fs:
        r=os.path.relpath(d+'/'+f,stage)
        if skipmain.startswith('red') and r==(real+'/🟦️.ts' if skipmain=='red' else real+'/'+skipmain[4:]): continue
        parts=r.split('/');at=out
        for q in parts[:-1]:
            at+='/'+q
            if os.path.islink(at):
                to=os.readlink(at);os.unlink(at);os.mkdir(at)
                for n in os.listdir(to):os.symlink(to+'/'+n,at+'/'+n)
            elif not os.path.isdir(at):os.mkdir(at)
        if os.path.islink(out+'/'+r):os.unlink(out+'/'+r)
        assert os.path.realpath(out+'/'+r).startswith(os.path.realpath(out)+'/'),r
        shutil.copyfile(d+'/'+f,out+'/'+r)
