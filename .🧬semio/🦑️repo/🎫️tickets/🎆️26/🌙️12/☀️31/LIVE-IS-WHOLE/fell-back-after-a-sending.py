"""⏪️ Counts silent losses of one kind: a Mac sent text Y written on text X, and live went on from X as if Y had never been. Seen by the journals: the next row of the path is again X, or is written on X although it is not the same text; or no row follows and live is X today. A case counts as open only if Y brought lines (against X) that live lacks today. Reads only. Usage, from the checkout root: python3 -I fell-back-after-a-sending.py <since YYYY-MM-DD> <out.tsv>"""
import collections,glob,hashlib,json,os,re,sys,time
since,OUT=sys.argv[1:3];W='/Users/Shared/semio-store/v1/';t0=time.mktime(time.strptime(since,'%Y-%m-%d'));J=collections.defaultdict(list);q=lambda x:re.sub(r'\s+','',x)
for f in glob.glob(W+'origins/*/segments/*.jsonl'):
    m=f.split('/')[-3]
    for l in open(f,encoding='utf8',errors='replace'):
        try:r=json.loads(l)
        except ValueError:continue
        p=r.get('path') or ''
        if p and '/🎫️tickets/' not in p:J[p].append((r['hlc'],m,r.get('operation'),r.get('sha256'),r.get('base')))
def lines(t):
    return set(map(q,t.split('\n')))
def text(s):
    g=glob.glob(W+'blobs/'+s[:2]+'/'+s+'*') if s else [];return open(g[0],encoding='utf8',errors='replace').read() if g and os.path.getsize(g[0])<8<<20 else None
K=collections.Counter();D=collections.Counter();out=[];ms=lambda h:int(h.split('-')[0])/1000
for p,R in J.items():
    R.sort();e=None
    for i,(h,m,o,y,x) in enumerate(R):
        if o=='delete' or not y or not x or x==y or ms(h)<t0:continue
        N=next((r for r in R[i+1:] if r[3]!=y),None)
        if N is not None:k='sent back to X' if N[3]==x else 'written on X' if N[4]==x and N[2]!='delete' else None
        else:
            if not os.path.isfile(p):continue
            if e is None:e=hashlib.sha256(open(p,'rb').read()).hexdigest()
            k='live is X today' if e==x else None
        if not k:continue
        K[k]+=1;a,b=text(y),text(x)
        if a is None or b is None:K['text too large or gone']+=1;out.append((k,'not read',time.strftime('%Y-%m-%d %H:%M',time.localtime(ms(h))),m,'',p));continue
        sb=lines(b);new=[l for l in a.split('\n') if len(q(l))>3 and q(l) not in sb]
        if not os.path.isfile(p):K['path gone by now']+=1;continue
        live=lines(open(p,encoding='utf8',errors='replace').read());miss=[l for l in new if q(l) not in live]
        if miss:K['OPEN: brought lines live lacks']+=1;D[time.strftime('%d.%m',time.localtime(ms(h)))]+=1;out.append((k,str(len(miss))+' of '+str(len(new)),time.strftime('%Y-%m-%d %H:%M',time.localtime(ms(h))),m,(N or ('','','','',''))[1],p))
        else:K['settled: all its lines are on live']+=1
with open(OUT,'w',encoding='utf8') as o:[o.write('\t'.join(r)+'\n') for r in sorted(out,key=lambda r:r[2],reverse=True)]
[print(n,k) for k,n in K.most_common()];print('open by day:',sorted(D.items(),key=lambda x:x[0][3:]+x[0][:2]));print('open paths:',len({r[5] for r in out if r[1]!='not read'}),'| by who wrote over it:',collections.Counter(r[4] for r in out if r[1]!='not read').most_common(8))
