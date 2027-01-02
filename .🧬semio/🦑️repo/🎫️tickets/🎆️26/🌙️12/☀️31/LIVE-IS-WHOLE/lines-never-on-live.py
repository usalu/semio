"""🧮️ For one text a Mac has and a stage replaces: which of its lines the stage lacks, and which of those no version of that path ever had, neither in git's history since a day nor in any sent version. Only those are somebody's own work. Reads only. Usage, from the checkout root: python3 -I lines-never-on-live.py <stage without -stage> <copy of the text> <path> [since, default 2026-11-01]"""
import glob,json,os,re,subprocess,sys
s,c,p=sys.argv[1:4];since=sys.argv[4] if len(sys.argv)>4 else '2026-11-01';k=lambda l:re.sub(r'\s+','',l)
f=os.path.expanduser('~/.local/share/semio/')+s+'-stage/tree/'+p;b={k(l) for l in open(f if os.path.exists(f) else p,encoding='utf8')};A=[l.strip() for l in open(c,encoding='utf8') if len(k(l))>3]
M=[l for l in A if k(l) not in b];W='/Users/Shared/semio-store/v1/';E=set();n=0
g=subprocess.run(['nice','-n','19','git','log','--since='+since,'--format=','-p','-U0','--',p],capture_output=True,text=True,timeout=100).stdout
for l in g.split('\n'):
    if l[:1] in '+-' and l[:3] not in('+++','---'):E.add(k(l[1:]))
for j in glob.glob(W+'origins/*/segments/*.jsonl'):
    for l in open(j,encoding='utf8',errors='replace'):
        if p in l:
            r=json.loads(l);q=r.get('sha256')
            if r['path']==p and q:
                for x in glob.glob(W+'blobs/'+q[:2]+'/'+q+'*'):n+=1;E|={k(y) for y in open(x,encoding='utf8',errors='replace')}
O=[l for l in M if k(l) not in E];print(p[-60:],'| lines',len(A),'| not in the set',len(M),'| never on live by history and',n,'sent versions:',len(O));[print('   ',l[:210]) for l in O[:45]]
