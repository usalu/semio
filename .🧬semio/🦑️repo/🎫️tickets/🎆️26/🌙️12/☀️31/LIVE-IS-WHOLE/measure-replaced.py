"""📏️ For a list of replaced texts (tab separated, as worker-readiness writes it: time, by, over, sum now, base, sum replaced, finding, path): which lines the replacing text took out of the replaced one, and which of them stand neither in that file on live now nor in one of my held stages nor anywhere in the same folder. Sorts by what is really gone, names the functions, tests and keys among it. Reads only. Usage, from the checkout root: python3 -I measure-replaced.py <list.tsv> <out.tsv>"""
import collections,glob,json,os,re,sys
W='/Users/Shared/semio-store/v1/blobs/';S=os.path.expanduser('~/.local/share/semio/');n=lambda x:re.sub(r'\s+','',x);held=collections.defaultdict(list);out=[];c=collections.Counter()
for f in glob.glob(S+'*-stage/stage.json'):
    d=json.load(open(f,encoding='utf8'))
    if 'live-is-whole' in str(d.get('laidBy')):
        for p in d['bases']:held[p].append(os.path.dirname(f)+'/tree/'+p)
def text(s):
    g=glob.glob(W+s[:2]+'/'+s+'*');return open(g[0],encoding='utf8',errors='replace').read() if g else None
def lines(t):return {n(x):x.strip() for x in t.split('\n') if len(n(x))>5 and not x.strip().startswith(('//','*','/*'))}
near={}
def folder(p):
    d=os.path.dirname(p)
    if d not in near:
        near[d]=set()
        for r,ds,fs in os.walk(d) if os.path.isdir(d) else ():
            for f in fs[:400]:
                q=os.path.join(r,f)
                if os.path.isfile(q) and os.path.getsize(q)<1<<20:near[d]|=set(lines(open(q,encoding='utf8',errors='replace').read()))
            if r.count('/')-d.count('/')>2:ds[:]=[]
    return near[d]
for l in open(sys.argv[1],encoding='utf8'):
    q=l.rstrip('\n').split('\t')
    if len(q)<8 or not re.fullmatch('[0-9a-f]{64}',q[5]):continue
    t,by,over,now,_,old,_,p=q[:8];a,b=text(old),text(now)
    if a is None or b is None:c['text not in the store']+=1;out.append((-1,t,by,over,p,'TEXT GONE',''));continue
    if not os.path.isfile(p):c['file no longer on live']+=1;out.append((-1,t,by,over,p,'FILE GONE',''));continue
    A,B=lines(a),lines(b);took=set(A)-set(B);live=set(lines(open(p,encoding='utf8',errors='replace').read()));gone=took-live
    for f in held.get(p,[]):
        if os.path.isfile(f):gone-=set(lines(open(f,encoding='utf8',errors='replace').read()))
    gone-=folder(p)
    names=re.findall(r'\b(?:fn|function|const|type|interface|struct|enum|trait|class)\s+(\w+)|(?:test|it)\(\s*["`\']([^"`\']{6,80})','\n'.join(A[x] for x in gone));w=[x or y for x,y in names];s=open(p,encoding='utf8',errors='replace').read();w=[x for x in dict.fromkeys(w) if x not in s]
    k='nothing gone' if not gone else 'names gone' if w else 'lines gone, all names there';c[k]+=1;out.append((len(w)*100+len(gone),t,by,over,p,k,f'{len(gone)} of {len(took)} taken, {len(A)} lines | '+', '.join(w[:12])))
out.sort(key=lambda x:-x[0]);open(sys.argv[2],'w',encoding='utf8').write('\n'.join('\t'.join(map(str,x)) for x in out)+'\n');print(dict(c))
for x in out[:45]:
    if x[0]>0:print(x[1][:12],x[2][3:],'over',x[3][3:],'|',x[6][:150],'|',x[4][-78:])
