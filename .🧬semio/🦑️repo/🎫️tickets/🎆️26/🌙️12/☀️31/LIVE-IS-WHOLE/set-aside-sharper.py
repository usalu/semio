"""🔬 Takes the list of set-aside-all.py and asks for each text how many of its unseen lines have no near relative on live either (same words in another form count as living on), and, for Macs that answer, whether the line stands in the person's own folder now. Changes nothing. Usage, from the checkout root: nice python3 -I set-aside-sharper.py <list.tsv> <out.tsv> [g1-mNN to ask …]"""
import collections,glob,json,os,re,sys,time
sys.path.insert(0,os.path.dirname(os.path.abspath(__file__)));import ask_mac
R=os.path.expanduser('~/.local/share/semio/set-aside-secured/');S='/Users/Shared/semio-store/v1/';ask=sys.argv[3:]
rows=[l.rstrip('\n').split('\t') for l in open(sys.argv[1],encoding='utf8')][1:];paths={r[6] for r in rows};sums=collections.defaultdict(set);pat=re.compile(r'"path":\s*("(?:[^"\\]|\\.)*")');hx=re.compile(r'[0-9a-f]{64}')
def walk(o):
    if isinstance(o,dict):
        if isinstance(o.get('path'),str) and o['path'] in paths:sums[o['path']].update(v for v in o.values() if isinstance(v,str) and hx.fullmatch(v))
        for v in o.values():
            if isinstance(v,(dict,list)):walk(v)
    elif isinstance(o,list):
        for v in o:
            if isinstance(v,(dict,list)):walk(v)
for f in glob.glob(S+'origins/*/segments/*.jsonl'):
    for l in open(f,encoding='utf8',errors='replace'):
        if any(json.loads(q) in paths for q in pat.findall(l)):
            try:walk(json.loads(l))
            except ValueError:pass
L=lambda b:{x.strip() for x in b.decode('utf8','replace').split('\n') if len(x.strip())>3};W=lambda x:frozenset(re.findall(r'\w{2,}',x))
mine={}
for m in ask:
    try:mine[m]=ask_mac.read(m,[r[6] for r in rows if r[0]==m])
    except BaseException as e:print(m,'no answer',str(e)[:80],file=sys.stderr)
out=[]
for m,at,s,n,_,_,p in rows:
    b=open(R+m+'/'+s,'rb').read();seen=L(open(p,'rb').read()) if os.path.isfile(p) else set()
    for x in sums[p]-{s}:
        q=S+'blobs/'+x[:2]+'/'+x
        if os.path.isfile(q):seen|=L(open(q,'rb').read())
    new=[x for x in L(b) if x not in seen];w=[W(x) for x in seen];w=[x for x in w if x];bag=set().union(*w) if w else set()
    def near(x):
        a=W(x)
        return not a or any(len(a&y)/len(a|y)>=.7 for y in w)
    far=[x for x in new if not near(x)];unknown={t for x in far for t in W(x)}-bag
    own='not asked' if m not in mine else 'no file' if not mine[m].get(p) else str(sum(x in L(mine[m][p]['data']) for x in far))+' of '+str(len(far))
    out.append([m,at,s,str(len(new)),str(len(far)),str(len(unknown)),own,p])
out.sort(key=lambda r:-int(r[4]))
open(sys.argv[2],'w',encoding='utf8').write('mac\tset aside\tsum\tnew lines\tof these without a near relative\twords never seen in this file\tin their folder now\tpath\n'+'\n'.join('\t'.join(r) for r in out)+'\n')
c=collections.defaultdict(list)
for r in out:c[r[0]].append(r)
for m in sorted(c,key=lambda m:-sum(int(r[4]) for r in c[m])):v=c[m];print(m,len(v),'files |',sum(int(r[3]) for r in v),'new lines |',sum(int(r[4]) for r in v),'without relative, in',sum(int(r[4])>0 for r in v),'files | 5 or more:',sum(int(r[4])>=5 for r in v))
for r in out[:16]:print(r[0],r[1],r[2][:8],r[3],r[4],r[5],r[6],r[7][-88:])
