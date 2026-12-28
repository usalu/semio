"""🧪️ Proves test-state-guard-stage in a scratch copy holding the stage tree, with an invented live state: what the three reaching tests of the live tree do to it without and with the guard, and repaired (with the files of the stages ahead in the copy), and what the preload costs. The real live tree is never written. Usage: python3 -I test-state-guard-proof.py <scratch copy> <bun>"""
import hashlib,json,os,statistics,subprocess,sys,tempfile
C,BUN=sys.argv[1:];R='/Users/ueli/Documents/semio/';S=os.path.expanduser('~/.local/share/semio/test-state-guard-stage/')
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';B=L+'⚡️caching/💾️storage/🔒️enforcement/📦️budget/';P=B+'🚧️fence/📜️script.ts'
assert not os.path.islink(C+'/.cache'),'the copy must have no linked .cache';bases=json.load(open(S+'stage.json'))['bases']
def read(path,which): return open((S+'tree/' if which=='new' else R)+path,'rb').read()
def tree(r): return {os.path.relpath(a+'/'+f,r):hashlib.sha256(open(a+'/'+f,'rb').read()).hexdigest()[:8] if os.path.isfile(a+'/'+f) else 'dir' for a,ds,fs in os.walk(r) for f in fs+ds}
def environment(live,receipt=True,variables=()):
    base=os.path.realpath(tempfile.mkdtemp(prefix='gp-',dir='/private/tmp'));os.makedirs(base+'/home');os.makedirs(base+'/tmp')
    e={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_') and k not in('BUN_OPTIONS','NODE_OPTIONS')}
    e.update(HOME=base+'/home',TMPDIR=base+'/tmp',NO_COLOR='1',SEMIO_REPO_SELF_REINSTALL='off',BUN_RUNTIME_TRANSPILER_CACHE_PATH='0')
    if live:
        root=base+'/live';named={'SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT':root,'SEMIO_MACHINE_STATE_DIRECTORY':root+'/.cache','SEMIO_WORKSPACE_ROOT':C};e.update({k:named[k] for k in variables})
        for x in ('b/p/m','b/d','b/r/m','b/l'): os.makedirs(root+'/.cache/'+x)
        for f,t in (('b/p/fixed.dir','anchor'),('b/d/image.json','{"maximumPhysicalBytes":34359738368}'))[:2 if receipt else 1]: open(root+'/.cache/'+f,'w').write(t)
        return e,root
    return e,None
reaching=[B+'🧪️tests/host-independent-fit.test.ts',L+'🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts',L+'🗂️workspaces/🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts']
STATE=('SEMIO_MACHINE_STATE_DIRECTORY',);SNAPSHOT=('SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT','SEMIO_WORKSPACE_ROOT','SEMIO_MACHINE_STATE_DIRECTORY')
for path,receipt,name,variables in [(p,True,n,v) for p in reaching for n,v in (('snapshot binding',SNAPSHOT),('state directory only',STATE))]+[(reaching[0],False,'snapshot binding',SNAPSHOT)]:
    for preload,test in (('old','old'),('new','old'),('new','new')):
        open(C+'/'+P,'wb').write(read(P,preload));open(C+'/'+path,'wb').write(read(path,test));e,live=environment(True,receipt,variables);before=tree(live)
        r=subprocess.run([BUN,'test','--timeout','30000','./'+path],cwd=C,env=e,capture_output=True,text=True,timeout=75);out=r.stdout+r.stderr
        after=tree(live);changed=sorted({k for k,v in set(after.items())^set(before.items()) if not k.startswith('.cache/scratch')})
        counts=[l.strip() for l in out.split('\n') if l.strip().endswith((' pass',' fail'))]
        print(f"{path.split('/🧪️tests/')[1]}: preload {preload}, test {test}, {name}{'' if receipt else ', live without an image receipt'}: exit {r.returncode} {counts} refused {out.count('may not write below')>0}, live {'UNCHANGED' if not changed else 'CHANGED '+str(changed[:4])}",flush=True)
probe=tempfile.mkdtemp(prefix='gc-',dir='/private/tmp')+'/cost.mjs'
open(probe,'w').write('import {writeFileSync,mkdirSync} from "node:fs";import {tmpdir} from "node:os";const t=performance.now();for(let i=0;i<2000;i++)writeFileSync(tmpdir()+"/w"+(i%50),"x");console.log(performance.now()-t);')
boot={'old':[],'new':[]};loop={'old':[],'new':[]}
for _ in range(9):
    for which in ('old','new'):
        open(C+'/'+P,'wb').write(read(P,which));e,_live=environment(False);code=f'const t=performance.now();await import({json.dumps(C+"/"+P)});console.log(performance.now()-t)'
        boot[which].append(float(subprocess.run([BUN,'-e',code],cwd=e['TMPDIR'],env=e,capture_output=True,text=True,timeout=75).stdout))
        loop[which].append(float(subprocess.run([BUN,'--preload',C+'/'+P,probe],cwd=e['TMPDIR'],env=e,capture_output=True,text=True,timeout=75).stdout))
for name,row,per in (('preload import',boot,1),('2000 writeFileSync',loop,2000)):
    old,new=(statistics.median(row[w]) for w in ('old','new'))
    print(f"{name}: median {old:.1f} -> {new:.1f} ms, best {min(row['old']):.1f} -> {min(row['new']):.1f} ms"+(f", per write +{(new-old)/per*1000:.0f} µs median, +{(min(row['new'])-min(row['old']))/per*1000:.0f} µs best" if per>1 else ''))
for path in [P]+reaching: open(C+'/'+path,'wb').write(read(path,'new'))
