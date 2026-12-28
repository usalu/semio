"""🚦️ Says for every sealed entry program of the hub whether its current snapshot holds the live text of the files a stage changed. Reads only. Usage: tools-taken-over.py <stage>; exit 0 when every entry that holds such a file holds the live text."""
import glob,hashlib,json,os,sys,time
R='/Users/ueli/Documents/semio/';Q=R+'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/'
S=os.path.join(R,json.load(open(Q+'🔣️.json'))['cacheDirectory']);sha=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.exists(p) else None
bases=json.load(open(os.path.expanduser('~/.local/share/semio/')+sys.argv[1]+'/stage.json'))['bases'];live={p:sha(R+p) for p in bases}
def walk(x,out):
    if isinstance(x,dict):
        for k,v in x.items():
            if k in live and isinstance(v,(str,dict)):out[k]=v if isinstance(v,str) else next((w for w in v.values() if isinstance(w,str) and len(w)==64),None)
            walk(v,out)
        p=x.get('path') or x.get('file')
        if p in live:out[p]=next((w for w in x.values() if isinstance(w,str) and len(w)==64),None)
    elif isinstance(x,list):
        if len(x)>1 and x[0] in live if x and isinstance(x[0],str) else False:out[x[0]]=next((w for w in x[1:] if isinstance(w,str) and len(w)==64),None)
        for v in x:walk(v,out)
bad=seen=0
for c in sorted(glob.glob(S+'/*/current.json')):
    d=json.load(open(c));dig=next((v for v in d.values() if isinstance(v,str) and len(v)==64),None);snap=os.path.join(os.path.dirname(c),str(dig)+'.json');out={}
    if os.path.exists(snap):walk(json.load(open(snap)),out)
    old=[p for p,h in out.items() if h!=live[p]]
    if out:seen+=1;bad+=bool(old)
    print(time.strftime('%d. %H:%M:%S',time.localtime(os.path.getmtime(c))),'OLD' if old else ('new' if out else 'none of the files'),len(out),str(d.get('entry'))[-70:],[(p[-40:],h and h[:8]) for p,h in out.items() if h!=live[p]][:2])
print('entries with changed files',seen,'still old',bad);sys.exit(0 if seen and not bad else 1)
