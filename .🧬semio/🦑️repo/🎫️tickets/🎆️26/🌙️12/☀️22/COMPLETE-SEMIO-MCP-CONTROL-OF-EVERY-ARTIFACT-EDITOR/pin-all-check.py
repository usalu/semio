# One queue turn after pin-check.py: the whole checkout rule in the build copy with the store laws; a red result gives the
# copy its files back. Queue as: NATIVE_FIRST=1 NATIVE_NEXT=2 NATIVE_MEMORY=2600 sh "$T/native-cargo.sh" --hold python3 "$T/pin-all-check.py"
import os,re,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__)); os.chdir(os.path.abspath(T+'/../../../../../../..'))
C='.cache/native-mcp/src'; G=T+'/🗑️generated/jobs'; os.makedirs(G,exist_ok=True)
S='🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store'
LANE=S+'/⚙️engine/🎞️live/📥️lifted/🏪️store/🛰️history-lane-commands-and-outbound/🦀️.rs'
run=lambda *a,**k: subprocess.run(a,**k)
def listed(script):
    plan=run(sys.executable,f'{T}/{script}',C,'--list',capture_output=True,text=True)
    if plan.returncode: sys.exit('error: '+plan.stdout+plan.stderr)
    return [line for line in plan.stdout.splitlines() if line.startswith('🧰️')]
saved={}
def keep(files):
    for f in files: saved.setdefault(f,open(f'{C}/{f}','rb').read())
def restore():
    for f,b in saved.items(): open(f'{C}/{f}','wb').write(b)
def apply(script):
    keep(listed(script))
    if run(sys.executable,f'{T}/{script}',C).returncode: restore(); sys.exit('error: apply '+script)
if 'fn release_checkout' not in open(f'{C}/{LANE}',encoding='utf8').read(): apply('pin-release.py')
apply('pin-all.py')
env={**os.environ,'NATIVE_FIRST':'1','NATIVE_MEMORY':'2600'}
packages=['semio-plugin','semio-os-store-durable-group','semio-os-store-tests-01','semio-os-store-tests-02','semio-os-store-tests-03','semio-os-store-tests-08']
check=run('sh',T+'/native-cargo.sh','check','--offline','--tests',*[w for p in packages for w in ('-p',p)],env=env,capture_output=True,text=True)
open(G+'/pin-all-check.log','w',encoding='utf8').write(check.stdout+check.stderr)
if check.returncode:
    restore(); print('error: does not compile, copy restored'); print('\n'.join(l for l in check.stderr.splitlines() if re.match(r'\s*(error|-->)',l))[:4000]); sys.exit(1)
print('CHECK-OK',flush=True)
# the queued publication law needs its test file and its module in the copy: brought in on its own, taken out again on red
Q=S+'/🧪️tests/🧪️published-reload/🦀️.rs'; X=S+'/🧪️tests/🧫️fixtures/🧫️published-reload/🔣️.json'
A=S+'/🧩️composition/🗄️durable-group/🧪️tests/🥧️companion/🦀️.rs'
new=[f for f in (Q,X) if not os.path.exists(f'{C}/{f}')]
for f in new:
    os.makedirs(os.path.dirname(f'{C}/{f}'),exist_ok=True); open(f'{C}/{f}','wb').write(open(f,'rb').read())
before=open(f'{C}/{A}',encoding='utf8').read()
if 'mod published_reload_tests;' not in before:
    open(f'{C}/{A}','w',encoding='utf8').write(before.replace('mod outbound_announcement_tests;\n','mod outbound_announcement_tests;\n#[path = "../../../../🧪️tests/🧪️published-reload/🦀️.rs"]\nmod published_reload_tests;\n'))
queued=run('sh',T+'/native-cargo.sh','check','--offline','--tests','-p','semio-os-store-durable-group',env=env,capture_output=True,text=True)
open(G+'/pin-queued-check.log','w',encoding='utf8').write(queued.stdout+queued.stderr)
if queued.returncode:
    open(f'{C}/{A}','w',encoding='utf8').write(before)
    for f in new: os.remove(f'{C}/{f}')
    print('error: the queued-publication law does not compile in the copy, taken out again'); print('\n'.join(l for l in queued.stderr.splitlines() if re.match(r'\s*(error|-->)',l))[:4000])
else: print('QUEUED-LAW-IN',flush=True)
sys.exit(run(sys.executable,T+'/test-each.py','pin-all',*[f'semio-os-store-tests-{n}' for n in ('01','02','03','04','05','08')],'semio-os-store-durable-group',env=env).returncode)
