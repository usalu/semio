"""🧪️ Proves fleet-status-stop-stage in a scratch copy with an invented live state: refused with it, allowed without it, and what the old file does to it. The real live tree is never named. Usage: python3 -I fleet-status-stop-proof.py <scratch copy> <bun>"""
import hashlib,json,os,subprocess,sys,tempfile
C,BUN=sys.argv[1:];p='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚢️fleet-status/🧪️tests/🟦️.ts';S=os.path.expanduser('~/.local/share/semio/fleet-status-stop-stage/')
assert not os.path.islink(C+'/.cache'),'the copy must have no linked .cache';d=json.load(open(S+'stage.json'));new=open(S+'tree/'+p,'rb').read();old=open(S+'base/'+d['bases'][p],'rb').read()
def tree(r): return {os.path.relpath(a+'/'+f,r):hashlib.sha256(open(a+'/'+f,'rb').read()).hexdigest()[:8] for a,_,fs in os.walk(r) for f in fs}
def run(name,code,env,shared):
    base=os.path.realpath(tempfile.mkdtemp(prefix='fs-',dir='/private/tmp'));live=base+'/live';home=base+'/home';tmp=base+'/tmp'
    for x in (home,tmp,live+'/.cache/b/p/m'): os.makedirs(x)
    open(live+'/.cache/b/p/fixed.dir','w').write('anchor');open(live+'/.cache/b/p/fixed.dmg','w').write('image');before=tree(live);open(C+'/'+p,'wb').write(code)
    e={k:v for k,v in os.environ.items() if not k.startswith('SEMIO_')};e.update(HOME=home,TMPDIR=tmp,NO_COLOR='1',SEMIO_REPO_SELF_REINSTALL='off',BUN_RUNTIME_TRANSPILER_CACHE_PATH='0',**{k:v.replace('@',live) for k,v in env.items()})
    r=subprocess.run([BUN,'test','--timeout','60000','-t','storage reader','./'+p],cwd=C,env=e,capture_output=True,text=True,timeout=200);out=r.stdout+r.stderr
    says=[l.replace(live,'<live>')[:170] for l in out.split('\n') if 'would write to' in l and 'throw' not in l][:1];print(f"{name}: exit {r.returncode}, {[l.strip() for l in out.split(chr(10)) if l.strip().endswith((' pass',' fail',' error'))]}, live {'UNCHANGED' if tree(live)==before else 'CHANGED '+str(sorted(set(tree(live).items())^set(before.items())))} {says}")
L={'SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT':'@'};M={'SEMIO_MACHINE_STATE_DIRECTORY':'@/.cache'}
run('new, live root set',new,L,1);run('new, state directory set',new,M,1);run('new, both set',new,{**L,**M},1);run('new, nothing set',new,{},0);run('OLD, live root set',old,L,1);run('OLD, state directory set',old,M,1)
open(C+'/'+p,'wb').write(new)
