"""🪦️ For every row "stood once, deleted on live" of the sieve: who deleted the path and whether that was on purpose. Apart are: on purpose (the cleaning commit of 30 December, a stage's own deletion, or the whole folder went), moved (within ten minutes of the deletion the same Mac wrote a file of the same name or the same content elsewhere, and it stands on live), a Mac's single deletion in a folder that still stands (knowing the newest text, or an older one), and not known. Only the first two drop out. Reads only. Usage, from the checkout root: python3 -I how-it-was-deleted.py <sieved.tsv> <out.tsv>"""
import bisect,collections,glob,json,os,subprocess,sys
I,OUT=sys.argv[1:3];R=[l.rstrip('\n').split('\t') for l in open(I,encoding='utf8') if l.startswith('4 stood')];P={r[6] for r in R};D=os.path.dirname(os.path.abspath(__file__));gone={x.strip() for x in open(D+'/deleted-on-30-december.txt',encoding='utf8')};S=os.path.expanduser('~/.local/share/semio/');st={}
for f in glob.glob(S+'*-stage/stage.json'):
    try:
        for p in json.load(open(f,encoding='utf8')).get('deletes') or []:st[p]=f.split('/')[-2]
    except Exception:pass
E=collections.defaultdict(list);N=collections.defaultdict(list);B={os.path.basename(p) for p in P}
for f in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    m=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get('path') or '';t=int(r['hlc'].split('-')[0])/1000 if 'hlc' in r else 0
        if p in P:E[p].append((t,m,r.get('operation'),r.get('sha256'),r.get('base')))
        if r.get('operation')!='delete' and os.path.basename(p) in B:N[m].append((t,p,r.get('sha256')))
for m in N:N[m].sort()
C={}
g=subprocess.Popen(['git','-c','core.quotepath=off','log','--no-renames','--diff-filter=D','--name-only','--format=%x01%h','HEAD'],stdout=subprocess.PIPE,text=True,encoding='utf8',errors='replace');h=''
for l in g.stdout:
    l=l.rstrip('\n')
    if l[:1]=='\1':h=l[1:]
    elif l in P:C.setdefault(l,h)
def kind(p):
    if os.path.exists(p):return 'stands on live by now',''
    if p in gone or C.get(p,'').startswith('3647b391'):return 'on purpose: cleaning commit of 30 December',''
    if p in st:return 'on purpose: a stage deletes it',st[p]
    if not os.path.isdir(os.path.dirname(p)):
        d=os.path.dirname(p)
        while d and not os.path.isdir(d):x,d=d,os.path.dirname(d)
        w='the whole folder went: '+x[-60:]
    else:w=''
    e=sorted(E.get(p,[]));z=e[-1] if e else None
    if z and z[2]=='delete':
        t,m=z[:2];k=bisect.bisect_left(N[m],(t-600,))
        while k<len(N[m]) and N[m][k][0]<=t+600:
            _,q,s=N[m][k]
            if q!=p and os.path.basename(q)==os.path.basename(p) and os.path.exists(q):return 'moved',q
            k+=1
        if w:return 'on purpose: the whole folder went',w
        prev=next((x[3] for x in reversed(e[:-1]) if x[3]),None);return ('one Mac deleted it, it knew the newest text' if prev is None or z[4]==prev else 'ONE MAC DELETED IT OVER A NEWER TEXT'),m
    if w:return 'on purpose: the whole folder went',w
    if p in C:return 'not known: a commit deleted it, no journal says who',C[p]
    return 'not known',''
K=collections.Counter();o=open(OUT,'w',encoding='utf8');Z={}
for r in R:
    a,b=Z.setdefault(r[6],None) or kind(r[6]);Z[r[6]]=(a,b);K[a]+=1;o.write('\t'.join((a,r[1],r[2],r[5],r[6],b))+'\n')
print(len(R),'rows,',len(P),'paths');[print(n,k) for k,n in K.most_common()]
