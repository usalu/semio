import os,sys,tomllib,glob,builtins,types,functools,collections
Z='/private/tmp/claude-501/s/738254330466/scratchpad';R='/Users/ueli/Documents/semio';os.chdir(R)
src=open(R+'/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/repair-locks.py').read()
src=src[:src.index("write = '--write'")]
src=src.replace("LOCKS = [p for p in git('ls-files', '-z', '--', '*Cargo.lock').split('\\0') if p and '🎫️tickets' not in p and os.path.exists(p)]","LOCKS = []")
src=src.replace("for text in (open(path, encoding='utf-8').read(), git('show', 'HEAD:' + path)):","for text in (open(path, encoding='utf-8').read(),):")
def over(p):
    rel=os.path.relpath(p,R) if os.path.isabs(p) else p
    for base in (Z+'/'+os.environ.get('STAGE','integration-7')+'/tree/',Z+'/stage-full/tree/'):
        if os.path.exists(base+rel): return base+rel
    return p
real_open=builtins.open
class P:
    def __getattr__(s,n): return getattr(os.path,n)
    def exists(s,p): return os.path.exists(over(p))
class O:
    path=P()
    def __getattr__(s,n): return getattr(os,n)
ns={'__name__':'rl'}
exec(compile(src,'repair','exec'),ns)
ns['os']=O()
ns['open']=lambda p,*a,**k: real_open(over(p),*a,**k)
# git() must never run
def nogit(*a): raise RuntimeError('git is not allowed')
ns['git']=nogit
locks=[]
for root,ds,fs in os.walk('.'):
    ds[:]=[d for d in ds if d not in ('node_modules','target','.git','🗑️generated','dist','.🧬semio','.nx','.venv','.cache') and '🎫️tickets' not in d]
    if 'Cargo.lock' in fs: locks.append(os.path.relpath(os.path.join(root,'Cargo.lock'),'.'))
ns['LOCKS'].extend(locks)
NEW={'semio-s-artifact-stdio-xlsx-base','semio-s-artifact-stdio-xlsx-worksheet-pin','semio-s-artifact-stdio-xlsx-base-commands','semio-s-artifact-stdio-xlsx-base-mutations'}
holders=[l for l in locks if any(f'name = "{n}"\n' in real_open(over(l)).read() for n in NEW)]
print('locks',len(locks),'holding xlsx',len(holders))
for h in holders:
    print('==',h)
    try:
        before,after,notes=ns['reconcile'](h)
        for n in notes: print('   ',n)
        real_open(Z+'/'+os.environ.get('STAGE','integration-7')+'-'+h.replace('/','_')[-90:]+'.after','w').write(after)
    except Exception as e:
        import traceback; print('   FAILED',repr(e)); traceback.print_exc(file=sys.stdout)
