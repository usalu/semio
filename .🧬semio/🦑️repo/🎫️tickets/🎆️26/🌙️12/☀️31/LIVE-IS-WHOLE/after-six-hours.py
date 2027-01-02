"""⏳️ For the texts that the six-hour rule laid over another one on live: what the text that went under (head) had brought against the common base and live lacks today, and whether both halves join by themselves. Writes each clean join below the out folder. Reads only. Usage, from the checkout root: python3 -I after-six-hours.py <list.json> <out folder>"""
import glob,hashlib,json,os,re,subprocess,sys,tempfile,time
I,O=sys.argv[1:3];W='/Users/Shared/semio-store/v1/blobs/';q=lambda x:re.sub(r'\s+','',x);os.makedirs(O,exist_ok=True);D=json.load(open(I,encoding='utf8'));D=D if isinstance(D,list) else next(v for v in D.values() if isinstance(v,list));P=''.join(open(f,encoding='utf8').read() for f in glob.glob(os.path.dirname(os.path.abspath(__file__))+'/replaced-and-settled-*.md'))
def b(s):
    g=glob.glob(W+s[:2]+'/'+s+'*') if s and re.match('[0-9a-f]{8}',s) else [];return open(g[0],'rb').read() if g else None
if '--keys' in sys.argv:print(len(D),json.dumps(D[0],ensure_ascii=False)[:900]);sys.exit()
K={};J=[]
for i,r in enumerate(sorted(D,key=lambda r:str(r.get('sent') or r.get('over') or ''),reverse=True)):
    p=r['path'];h,x=r.get('head'),r.get('base');t=r['sha256'];live=open(p,'rb').read() if os.path.isfile(p) else None;H,X=b(h),b(x);n='/'.join(p.split('/')[-3:]) in P or '/'.join(p.split('/')[-2:]) in P;k=''
    if live is None:k='gone by now'
    elif h=='delete':k='HAD BEEN DELETED and came back'
    elif H is None:k='no copy of the one below'
    elif hashlib.sha256(live).hexdigest()!=t:k='live went on since'
    new=[l for l in (H or b'').decode('utf8','replace').split('\n') if len(q(l))>3 and q(l) not in q((X or b'').decode('utf8','replace'))] if H else [];lv=q((live or b'').decode('utf8','replace'));miss=[l for l in new if q(l) not in lv]
    if not k or k=='live went on since':
        if not miss:k+=' | nothing of it is lacking'
        elif X is None:k+=' | no base known'
        else:
            with tempfile.TemporaryDirectory() as d:
                for a,c in(('l',live),('x',X),('h',H)):open(d+'/'+a,'wb').write(c)
                m=subprocess.run(['git','merge-file','-p',d+'/l',d+'/x',d+'/h'],capture_output=True)
            if m.returncode==0:open(f'{O}/{i}','wb').write(m.stdout);k+=' | JOINS CLEANLY'
            else:k+=' | CLASHES'
    K[k]=K.get(k,0)+1;J.append((i,p,k,len(miss),len(new)));print(i,str(r.get('sent'))[:19],r.get('origin'),'|',k,'|',len(miss),'of',len(new),'lines lacking',('| among the 190' if n else ''),'|',p[-96:])
print(K);json.dump(J,open(O+'/list.json','w'),ensure_ascii=False)
