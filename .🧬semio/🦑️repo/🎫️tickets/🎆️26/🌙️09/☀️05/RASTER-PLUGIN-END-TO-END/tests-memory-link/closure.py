"""🕸️ Writes the rlibs Cargo hands the linker for one test unit, from the fingerprints of its lane. Usage: TM=<work folder> closure.py <unit folder of the test> <lane build folder>"""
import os,sys,glob,json,struct
TM=os.path.abspath(os.environ['TM']); unit=os.path.abspath(sys.argv[1]); lane=os.path.abspath(sys.argv[2])
by={}
for f in glob.glob(lane+'/*/*/fingerprint/*'):
    n=os.path.basename(f)
    if n.startswith(('lib-','build-script-')) and not n.endswith('.json'):
        h=open(f).read().strip()
        if len(h)==16: by[struct.unpack('<Q',bytes.fromhex(h))[0]]=os.path.dirname(os.path.dirname(f))
def deps(d):
    for f in glob.glob(d+'/fingerprint/*.json'):
        if not os.path.basename(f).startswith('run-'): yield from json.load(open(f))['deps']
newest={}
for d in glob.glob(lane+'/*/*'):
    for r in glob.glob(d+'/out/*.rlib'):
        k=os.path.basename(r)[3:].rsplit('-',1)[0]
        if k not in newest or os.path.getmtime(r)>newest[k][0]: newest[k]=(os.path.getmtime(r),d)
seen=set(); todo=[unit]; missing=[]; out=[]
while todo:
    d=todo.pop()
    for dep in deps(d):
        child=by.get(dep[3]) or newest.get(dep[1],(0,None))[1]
        if child is None: missing.append(dep[1])
        elif child not in seen:
            seen.add(child); todo.append(child)
for d in seen:
    r=glob.glob(d+'/out/*.rlib')
    if r: out.append(max(r,key=os.path.getmtime))
one={}
for r in sorted(out,key=os.path.getmtime): one[os.path.basename(r).rsplit('-',1)[0]]=r
out=list(one.values())
open(TM+'/inputs.txt','w').write('\n'.join(sorted(out)))
print('units',len(seen),'rlibs',len(out),'GiB',round(sum(map(os.path.getsize,out))/2**30,2),'unresolved edges',len(missing),sorted(set(missing))[:8])
