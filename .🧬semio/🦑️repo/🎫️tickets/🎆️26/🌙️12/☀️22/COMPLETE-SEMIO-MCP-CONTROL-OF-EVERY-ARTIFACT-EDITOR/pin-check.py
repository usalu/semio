# One queue turn: the store rule of pin-release.py and its law go into the build copy, the store laws run, and on a red
# result the copy gets its files back. Queue as: NATIVE_FIRST=1 NATIVE_NEXT=2 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold python3 "$T/pin-check.py"
import os,re,shutil,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__)); os.chdir(os.path.abspath(T+'/../../../../../../..'))
C='.cache/native-mcp/src'; G=T+'/🗑️generated/jobs'; os.makedirs(G,exist_ok=True)
run=lambda *a,**k: subprocess.run(a,**k)
plan=run(sys.executable,T+'/pin-release.py',C,'--list',capture_output=True,text=True)
if plan.returncode: sys.exit('error: '+plan.stdout+plan.stderr)
LAW='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧪️tests/🧪️viewer-head/🦀️.rs'
files=[line for line in plan.stdout.splitlines() if line.startswith('🧰️')]+[LAW]
saved={f:open(f'{C}/{f}','rb').read() for f in files}
def restore():
    for f,b in saved.items(): open(f'{C}/{f}','wb').write(b)
if run(sys.executable,T+'/pin-release.py',C).returncode: restore(); sys.exit('error: apply')
s=open(f'{C}/{LAW}',encoding='utf8').read(); law=open(T+'/pin-release-law.rs',encoding='utf8').read()
if 'an_edit_after_a_checkout_is_shown' not in s:
    i=s.index('async fn a_content_revision_names_a_head'); i=s.rindex('\n\n',0,i)+2
    open(f'{C}/{LAW}','w',encoding='utf8').write(s[:i]+law+'\n'+s[i:])
env={**os.environ,'NATIVE_FIRST':'1','NATIVE_MEMORY':'2600'}
check=run('sh',T+'/native-cargo.sh','check','--offline','-p','semio-plugin','-p','semio-os-store-tests-08',env=env,capture_output=True,text=True)
open(G+'/pin-check.log','w',encoding='utf8').write(check.stdout+check.stderr)
if check.returncode:
    restore(); print('error: does not compile, copy restored'); print('\n'.join(l for l in check.stderr.splitlines() if re.match(r'\s*(error|-->)',l))[:4000]); sys.exit(1)
print('CHECK-OK',flush=True)
sys.exit(run(sys.executable,T+'/test-each.py','pin-store',*[f'semio-os-store-tests-{n}' for n in ('02','04','05','08')],env=env).returncode)
