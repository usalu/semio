"""🔏️ Waits until one stage is live, then follows for <minutes> how the named machines seal their tools: last promotion, behind since, first refused import. Rings at once when a machine that sealed before fails. Reads only. Usage: watch-seal.py <stage> <minutes> <g1-m10,g1-m21,g1-m17>"""
import hashlib,json,os,re,sys,time
st,mins,ms=sys.argv[1],float(sys.argv[2]),sys.argv[3].split(',');S='/Users/Shared/semio-store/v1/origins/';B=os.path.expanduser('~/.local/share/semio/')+st;L='/Users/ueli/Documents/semio/'
h=lambda p:hashlib.sha256(open(p,'rb').read()).hexdigest() if os.path.isfile(p) else None
P=list(json.load(open(B+'/stage.json'))['bases']);W={p:h(B+'/tree/'+p) for p in P};f=lambda t:time.strftime('%T',time.localtime(t/1000)) if t else '-'
def look(m):
    try:p=json.load(open(S+m+'/promoted.json'))
    except(OSError,ValueError):p={}
    try:
        q=S+m+'/promotion-failure.json';x=json.load(open(q)) if time.time()-os.path.getmtime(q)<1500 else {}
    except(OSError,ValueError):x={}
    bad=next((l for l in x.get('lines',[]) if 'is not promoted' in l),'')
    return p.get('promotedAtMs'),p.get('behindSinceMs'),x.get('updatedMs',0),bad[-230:]
end=time.time()+6*3600
while time.time()<end and not all(h(L+p)==W[p] for p in P):time.sleep(30)
if time.time()>=end:print('never came live');sys.exit(1)
t0=time.time()*1000;print(time.strftime('%T'),st,'is live');old={m:look(m) for m in ms};end=time.time()+60*mins
for m in ms:print(' before',m,'promoted',f(old[m][0]),'behind since',f(old[m][1]),old[m][3])
while time.time()<end:
    now={m:look(m) for m in ms}
    for m in ms:
        if m!='g1-m17' and now[m][3] and now[m][2]>t0:print(time.strftime('%T'),'RING',m,now[m]);sys.exit(2)
    if all((now[m][0]or 0)>t0 for m in ms):break
    time.sleep(30)
for m in ms:n=look(m);print(time.strftime('%T'),m,'promoted',f(n[0]),'behind since',f(n[1]),'| refusal',f(n[2]),n[3])
