"""🔢 For every file live names and lacks (own-texts-record/*-named-by-live.tsv): on how many running Macs does it lie, and in how many different texts? Writes 🗑️generated/how-often-written.tsv. Reads only. Usage, from the checkout root: python3 -I how-often-written.py"""
import collections,glob,os,sys,time
T=os.path.dirname(os.path.abspath(__file__));sys.path.insert(0,T);import ask_mac
P=sorted({l.split('\t')[0] for f in glob.glob(os.path.expanduser('~/.local/share/semio/own-texts-record/*-named-by-live.tsv')) for l in open(f,encoding='utf8') if '/' in l.split('\t')[0]});P=[p for p in P if '🎫️tickets/' not in p and not os.path.lexists(p)];W=collections.defaultdict(dict)
for m in ('m01','m07','m10','m14','m15','m16','m18','m21'):
    for p,r in ask_mac.read('g1-'+m,P,large=True).items():
        if r:W[p][m]=(r.get('sha256','too large')[:8],r.get('mtimeMs',0)/1000)
n=collections.Counter(len({h for h,_ in v.values()}) for v in W.values())
with open(T+'/🗑️generated/how-often-written.tsv','w',encoding='utf8') as f:
    for p in P:f.write('\t'.join([str(len({h for h,_ in W[p].values()})),p]+[f"{m} {h} {time.strftime('%d. %H:%M',time.localtime(t))}" for m,(h,t) in W[p].items()])+'\n')
print(time.strftime('%T'),len(P),'files live names and lacks;','different texts -> files:',dict(sorted(n.items())),'| nobody running:',len(P)-len(W))
t=[p for p in P if len({h for h,_ in W[p].values()})>1];print('tests or data among the doubled:',sum('🧪️' in p or p.endswith('.json') for p in t),'of',len(t))
