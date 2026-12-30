"""🛰️ One step of our hub line on open workers: `python3 -I worker-runs.py <step>`. Takes the files from the queued scripts, checks banned-check.py, runs worker-only.sh and writes 🗑️generated/w-<step>.log with the checksum of the stage text it ran."""
import hashlib,json,os,re,subprocess,sys
T=os.path.dirname(os.path.abspath(__file__));W=T+'/../FAST-LANDINGS-AND-TESTS';os.chdir('/Users/ueli/Documents/semio');H=os.path.expanduser('~/.local/share/semio/')
def quoted(script,line_start=None):
    t=open(T+'/'+script,encoding='utf-8').read()
    if line_start: t='\n'.join(l for l in t.split('\n') if l.startswith(line_start))
    return t
def paths(text,variables={}):
    out=[]
    for w in re.findall(r'"([^"\n]+)"',text):
        for k,v in variables.items(): w=w.replace('$'+k+'/',v+'/')
        if w.startswith('🧰️') and re.search(r'\.(ts|tsx|py)$',w) and w not in out: out.append(w)
    return out
def var(script,name): return re.search(r'\b%s="([^"]+)"'%name,quoted(script))[1]
def step(name):
    first=json.load(open(T+'/marker-and-rebuild-tests.json'))['first']
    if name.startswith('marker-'): i=int(name[-1])-1; return 'marker-and-rebuild-CHECK-stage',first[[0,4,8][i]:[4,8,11][i]]
    if name=='sd-live': return 'live',paths(quoted('stream-decoding-live.sh','for f in'))
    if name=='sd-rest': return 'stream-decoding-stage',paths(quoted('stream-decoding-rest.sh','timeout'))
    if name=='sd-oracle': return 'stream-decoding-stage',paths(quoted('stream-decoding-oracle.sh','timeout'))
    producer='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/'
    if name=='producer-settles': return 'producer-test-settles-CHECK-stage',[producer+'📦️dependencies/💾️storage/🧪️tests/🏭️producer/🔁️reuse/🟦️.ts']
    marker=producer+'🛰️fleet-fetch/📦️install/🧪️tests/🔖️ready-marker/🟦️.ts'
    if name=='ready-marker': return 'install-ready-marker-stage',[marker]
    if name=='ready-marker-red': return 'install-ready-marker-red-check-stage',[marker]
    if name.startswith('repeat-red'):
        s='repeat-pause-red.sh';return 'repeat-pause-red%s-stage'%('2' if name.endswith('2') else ''),[var(s,'M')+'/🧪️tests/🔄️loop.test.ts']
    if name=='stage-completion': return 'stage-completion-adopted-stage',[var('stage-completion-repair.sh','F')]
    if name=='missing-file': return 'missing-file-cause-stage',paths(quoted('missing-file-checks.sh'),{'R':var('missing-file-checks.sh','R')})
    if name=='gate-41-two': return 'mesh-41-CHECK-ONLY-stage',paths(quoted('gate-41-two.sh','nice'))
    if name=='provisioning': return 'provisioning-folder-stays-stage',[var('provisioning-tests.sh','F')]
    if name=='healer': return 'healer-collect-pause-stage',paths(quoted('healer-collect-pause-tests.sh','set --'),{'H':var('healer-collect-pause-tests.sh','H')})
    sys.exit('unknown step')
def checksum(stage):
    if stage=='live': return '-'
    d=json.load(open(H+stage+'/stage.json'));h=hashlib.sha256()
    for p in sorted(d['bases']):
        f=H+stage+'/tree/'+p;h.update(p.encode()+(open(f,'rb').read() if os.path.isfile(f) else b''))
    return h.hexdigest()[:12]
def queued(pid):
    return [w for w in subprocess.run(['ps','-ww','-o','command=','-p',pid],capture_output=True,env={'LC_ALL':'en_US.UTF-8'}).stdout.decode().split() if w.startswith('🧰️') and '🧪️tests' in w]
if __name__=='__main__':
    name=sys.argv[1]
    stage,files=('live',queued(sys.argv[2])) if name.startswith('dependency-live') else step(name)
    assert files,'no files'
    log=open(T+'/🗑️generated/w-%s.log'%name,'a',encoding='utf-8');print('STEP',name,'stage',stage,'text',checksum(stage),len(files),'files',file=log,flush=True)
    for f in files: print(' ',f,file=log,flush=True)
    code=subprocess.run([sys.executable,'-I',T+'/banned-check.py',*files],stdout=log,stderr=log).returncode
    if code==0: code=subprocess.run(['sh',W+'/worker-only.sh','test',stage,*files],env={**os.environ,'WORKER_ONLY_MINUTES':'180'},stdout=log,stderr=subprocess.STDOUT).returncode
    else: code=75
    print('EXIT',code,file=log,flush=True);print('\n'.join(l for l in open(log.name,encoding='utf-8').read().split('\n') if ' RESULT ' in l or l.startswith('EXIT')));sys.exit(code)
