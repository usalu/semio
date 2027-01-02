"""🐚️ Rings when something new is lacking for what everybody starts from to load on live (framework package, shell, renderer, 3D host, 2D board, wgpu frame worker, ui), or when nothing is lacking any more. Names the first missing link of each start, who sent the file that asks for it and when, and how many starts it holds up. Looks every four minutes with loads-whole.py; a new fault must be there in two looks three minutes apart, so the author has a line within ten. Reads live and the store only. Usage, from the checkout root: python3 -I shell-bell.py <hours>"""
import collections,glob,hashlib,json,os,re,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));E='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/'
START={'framework':'🧰️framework/📦️packages/🟦️typescript/🟦️.ts','renderer':E+'🎯️targets/⚛️react/📦️packages/🟦️typescript/🟦️.tsx','shell':E+'🧱️elements/🏛️ShellHost/🟦️.tsx','3D host':E+'🧱️elements/🌐️World3dHost/🟦️.tsx','2D board':E+'🧱️elements/🖥️Board2dHost/🟦️.tsx','frame worker':E+'🎯️targets/🧊️wgpu/🎞️frame-worker/🟦️.ts','ui':'🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🟦️.tsx'}
def look():
    out={}
    for n,f in START.items():
        if not os.path.isfile(f):sys.exit(f'NO LOOK at {n}: its starting file is not on live: {f}')
        o=subprocess.run(['nice','python3','-I',T+'/loads-whole.py','-',f,'--whole-paths'],capture_output=True,text=True,timeout=300)
        if o.returncode or 'files followed' not in o.stdout or o.stdout.startswith('1 files'):sys.exit(f'NO LOOK at {n}: '+(o.stderr or o.stdout)[-300:])
        for l in o.stdout.split('\n')[1:]:
            if l.strip():a,q,p=l.strip().split(' | ');out.setdefault((a.strip(),q),[set(),p.replace('asked by ','')])[0].add(n)
    return out
def sender(p):
    h=hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else '';s=[]
    for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
        if time.time()-os.path.getmtime(f)<172800:s+=[(int(r['hlc'].split('-')[0])/1000,f.split('/')[-3]) for r in (json.loads(l) for l in open(f,encoding='utf8',errors='replace') if h and h in l) if r['path']==p]
    return 'sent by %s %s'%(min(s)[1],time.strftime('%d. %T',time.localtime(min(s)[0]))) if s else 'of an older day'
def show(d,keys):
    for k in sorted(keys,key=lambda k:-len(d[k][0])):print('  ',*k,'\n      asked by',d[k][1],sender(d[k][1]),'\n      holds up',', '.join(sorted(d[k][0])))
was=look();end=time.time()+3600*float(sys.argv[1]);print(time.strftime('%T'),len(was),'things lacking at the start');show(was,was);sys.stdout.flush()
while time.time()<end:
    time.sleep(240);now=look();new=now.keys()-was.keys()
    if new:time.sleep(180);now=look();new=now.keys()-was.keys()
    if new or was and not now:print(time.strftime('%T'),'NEW:' if new else 'NOTHING LACKS, all of them load by reading');show(now,new);sys.exit()
    if now.keys()!=was.keys():print(time.strftime('%T'),'came:',*[k[1][-90:] for k in was.keys()-now.keys()],sep='\n   ',flush=True)
    was=now
print(time.strftime('%T'),'nothing new in the time given')
