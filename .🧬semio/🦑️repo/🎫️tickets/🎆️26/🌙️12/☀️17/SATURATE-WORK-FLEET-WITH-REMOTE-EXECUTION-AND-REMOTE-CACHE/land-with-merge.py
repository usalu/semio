"""🛬️ Lands a stage on a tree others keep editing: merges it onto the live tree with land-chain-stage.py (git three-way), lands it, and starts again only when the landing refused for a stale base or a rebase conflict that git merges without a conflict. A failed gate or a real conflict ends it.
Usage, from the checkout root: python3 -I land-with-merge.py <stage> <name> <title> [tries]"""
import json,os,re,shutil,subprocess,sys,time
os.environ["SEMIO_REPO_SELF_REINSTALL"]="off"
stage,name,title=sys.argv[1:4];tries=int(sys.argv[4]) if len(sys.argv)>4 else 5
T=os.path.dirname(os.path.abspath(__file__));G=T+'/🗑️generated/day-1226';S=os.path.expanduser('~/.local/share/semio');E=S+'/empty-lower';os.makedirs(E+'/tree',exist_ok=True)
def note(t): open(G+f'/land-{name}.chain','a').write(time.strftime('%H:%M:%S ')+t+'\n')
for n in range(1,tries+1):
    for w in range(120):
        f=subprocess.run([sys.executable,'-I',T+'/land-preflight.py'],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
        if f.returncode==0: break
        if w%5==0: note(f'try {n}: live is not clean, waiting: '+' | '.join(l.strip() for l in f.stdout.splitlines() if 'NOT CLEAN' in l or '->' in l or 'Cargo.toml' in l)[:400])
        time.sleep(30)
    else: note(f'try {n}: live stayed unclean for an hour, stopped');sys.exit(1)
    out=f'{S}/{name}-{n}-stage'
    if os.path.exists(out): shutil.rmtree(out)
    b=subprocess.run([sys.executable,'-I',T+'/land-chain-stage.py',out,title,E,stage],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True)
    if b.returncode: note(f'try {n}: real conflict, stopped: '+b.stdout.strip()[-300:]);sys.exit(1)
    p=out+'/stage.json';d=json.load(open(p));d.pop('after',None);json.dump(d,open(p,'w'),ensure_ascii=False,indent=2)
    for f,h in d['bases'].items():
        c=f'{out}/base/{f}'
        if h and os.path.isfile(c) and not os.path.exists(f'{out}/base/{h}'): shutil.copyfile(c,f'{out}/base/{h}')
    note(f'try {n}: {b.stdout.strip().splitlines()[-1]}, landing')
    log=f'{G}/land-{name}-{n}.log'
    with open(log,'wb') as h: code=subprocess.run(['/Users/ueli/.local/bin/repo','land',out,'--rebase','--language=en'],stdin=subprocess.DEVNULL,stdout=h,stderr=h).returncode
    t=open(log,errors='replace').read()[-6000:]
    if code==0: note(f'try {n}: LANDED');sys.exit(0)
    drift=re.findall(r'^(\S.*?): (\w+) is declared but .* does not export it \[not on the live tree',open(log,errors='replace').read(),re.M)
    if drift and all(os.path.exists(f) and re.search(r'export[^;]{0,40}\b'+x+r'\b',open(f.replace('.d.mts','.mjs')).read()) for f,x in drift): note(f'try {n}: live edited a declaration and its module after the merge, merging again');stage=out;continue
    if not re.search(r'^(Stale base|Rebase conflict)',t,re.M): note(f'try {n}: ended with {code}, stopped: '+' | '.join(t.strip().splitlines()[-3:])[:400]);sys.exit(1)
    note(f'try {n}: live moved, merging again');stage=out
note('tries used up')
