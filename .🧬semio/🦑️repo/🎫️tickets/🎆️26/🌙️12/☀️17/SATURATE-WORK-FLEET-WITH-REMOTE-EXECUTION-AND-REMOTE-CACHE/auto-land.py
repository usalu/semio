"""🛬 Lands the small stages `mNN-code-N-stage` of worker-readiness by itself: only new files, at most 60, none on live, no manifest, lock, tool or sync file, none that git ignores; everything else is left for a reader."""
import glob,json,os,re,subprocess,sys,time
os.chdir('/Users/ueli/Documents/semio');H=os.path.expanduser('~/.local/share/semio/');D='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/'
E={**os.environ,'SEMIO_REPO_SELF_REINSTALL':'off','SEMIO_LAND_REMOTE':'never'};told=set();end=time.time()+float(sys.argv[1])
MAN={'Cargo.toml','Cargo.lock','package.json','📋️project.json','tsconfig.json'};TOOL=('🦑️repo/🔨️modules/','🏃️process/','🤝️shared-worktree','📚️library/','.github/')
def why(s):
    j=json.load(open(s+'/stage.json'));b=j['bases']
    if j.get('deletes'):return 'deletes'
    if not b or len(b)>60:return f'{len(b)} files'
    for p,x in b.items():
        n=p.split('/')[-1]
        if x is not None:return 'an edit: '+p[-60:]
        if os.path.lexists(p):return 'on live already: '+p[-60:]
        if n in MAN or n.endswith('.lock'):return 'a manifest: '+p[-60:]
        if any(t in p for t in TOOL):return 'a tool file: '+p[-60:]
        if p.startswith('/') or '..' in p.split('/') or not os.path.isfile(s+'/tree/'+p):return 'path: '+p[-60:]
    if subprocess.run(['git','-c','core.fsmonitor=false','check-ignore','-q','--stdin'],input='\n'.join(b).encode()).returncode==0:return 'ignored by git'
while time.time()<end:
    for f in sorted(glob.glob(H+'m[0-9][0-9]-code-*-stage/stage.json')):
        s=os.path.dirname(f);n=os.path.basename(s)
        if n in told or not re.fullmatch(r'm\d\d-code-\d+-stage',n) or glob.glob(H+n+'-rollback-*') or time.time()-os.path.getmtime(f)<25:continue
        told.add(n)
        try:w=why(s)
        except Exception as e:w=repr(e)[:80]
        if w:
            if not w.startswith('on live'):print(time.strftime('%T'),n,'LEFT FOR A READER:',w,flush=True)
            continue
        o=subprocess.run(['python3','-I',D+'apply-stage.py',n,'--unsent-read','--write'],env=E,capture_output=True,text=True);l=[x for x in o.stdout.split('\n') if x and not x.startswith('UNSENT')]
        q=subprocess.run(['python3','-I',D+'published.py',n,'--minutes=3'],env=E,capture_output=True,text=True).stdout.strip().split('\n')[-1]
        print(time.strftime('%T'),n,'LANDED' if ' LIVE True ' in (l[-1] if l else '') else 'NOT LANDED '+(l[-1] if l else o.stderr[-120:])[:160],'|',q[9:80],flush=True)
    time.sleep(15)
