"""🔎️ For every run in the overlay pool: which files of the sealed image it ran from had changed live after the capture (upper bound: content differs now, or changed at any time after the capture), and which of them an earlier stage in the same slot had written. Usage: python3 -I pool-image-exposure.py <run id prefix>..."""
import glob,hashlib,json,os,re,sys
R='/Users/ueli/Documents/semio/';I=R+'.🧬semio/🦑️repo/⚡️cache/implementation/1890b1fdaf4975e9/'
images=sorted((os.path.getmtime(f)*1000,f) for f in glob.glob(I+'*.json') if re.fullmatch(r'[0-9a-f]{64}\.json',os.path.basename(f)));memo={}
def changed(at,f):
    if f not in memo:
        out={}
        for row in json.load(open(f))['files']:
            try: s=os.stat(R+row['path']);same=hashlib.sha256(open(R+row['path'],'rb').read()).hexdigest()==row['sha256']
            except FileNotFoundError: out[row['path']]=float('inf');continue
            if not same or s.st_ctime*1000>at: out[row['path']]=s.st_ctime*1000
        memo[f]=out
    return memo[f]
slots={}
for d in sorted(sum((glob.glob(R+'.cache/f/runs/'+p+'*') for p in sys.argv[1:]),[])):
    try: log=open(d+'/output.log',encoding='utf8',errors='replace').read(400000)
    except OSError: continue
    m=re.search(r'overlay \S*/(pool-\d) \((\w+)\)',log)
    if not m: continue
    run=json.load(open(d+'/run.json'));start=run['startedAtMs'];end=run.get('finishedAtMs') or float('inf');stage=re.search(r'semio/(\S+?)(?= |$)',run['command'].replace('/.local/share/',' ',1)) 
    stage=re.search(r'/share/semio/([^/ ]+)',run['command']).group(1);said=re.search(r'snapshot ([0-9a-f]{12})',log)
    pick=[x for x in images if said and os.path.basename(x[1]).startswith(said[1])] or [x for x in images if x[0]<=start][-1:]
    at,image=pick[0];c={p for p,t in changed(at,image).items() if t<=end or t==float('inf')};late={p for p,t in changed(at,image).items() if t>end}
    try: own=set(json.load(open(os.path.expanduser('~/.local/share/semio/')+stage+'/stage.json'))['bases'])
    except OSError: own=set();print('   stage folder gone:',stage)
    if m[2]=='built': slots[m[1]]=set()
    if m[1] not in slots: print('   history of',m[1],'before this run not in the logs')
    earlier=slots.setdefault(m[1],set())
    print(os.path.basename(d)[9:15],m[1],m[2],stage,'exit',run.get('exitCode'),run['command'].split()[2],'image',os.path.basename(image)[:8],'| changed since capture',len(c),'(+%d changed after the run)'%len(late),'| written earlier in the slot and changed:',[p.split('📚️library/')[-1] for p in sorted((c&earlier)-own)],'only after the run:',[p.split('📚️library/')[-1] for p in sorted((late&earlier)-own)] if m[2]!='built' else 'cold build, sampled proof')
    slots[m[1]]|=own
for at,f in images[-3:]: print(os.path.basename(f)[:8],[p.split('📚️library/')[-1] for p in changed(at,f)][:12],len(changed(at,f)))
