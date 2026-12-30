"""🧪️ Runs the tests of the joined gate 41 in its check form through `repo stage test`: every test file of the mesh, the healer, the account and the stage itself that `banned-tests.md` allows. The directory law is left out (another session runs it first)."""
import json,os,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));C=os.path.expanduser('~/.local/share/semio/mesh-41-CHECK-ONLY-stage');R='/Users/ueli/Documents/semio'
os.chdir(R);M='🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/';found=set(json.load(open(C+'/stage.json'))['bases'])
for top in(M+'🕸️mesh',M+'🚑️healer'):
    for base,_,names in os.walk(top): found|={base+'/'+n for n in names}
run=[]
for p in sorted(found):
    if '/🧪️tests/' not in p or not p.endswith('.ts') or p.endswith('.d.ts') or '🗂️directory' in p or '/🧫' in p or '🔬️confined' in p: continue
    text=open(C+'/tree/'+p if os.path.exists(C+'/tree/'+p) else p).read()
    if 'test(' not in text and 'test.' not in text: continue
    if subprocess.run([sys.executable,'-I',T+'/banned-check.py',p],stdout=subprocess.DEVNULL).returncode==0: run.append(p)
    else: print('NOT RUN, banned:',p[-80:],flush=True)
print(len(run),'files',flush=True)
code=subprocess.run(['nice','-n','15','repo','stage','test',C,'--language','en','--',*run],env={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LAND_REMOTE':'never','SEMIO_TEST_FILE_OFFLOAD':'never'}).returncode
print('gate 41 tests exit',code,'files',len(run));sys.exit(code)
