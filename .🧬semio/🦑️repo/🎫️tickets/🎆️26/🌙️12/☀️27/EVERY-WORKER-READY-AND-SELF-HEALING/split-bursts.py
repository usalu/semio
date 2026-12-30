"""🌊️ Moves files that were written in a mass (more than 300 in the same ten minutes, as a rebaseline or resync does) and have the size of live from a worker's likely own list to the rest. Usage: split-bursts.py <m06>"""
import collections,json,os,sys,time
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';m=sys.argv[1];a=json.load(open(S+m+'-likely-own.json'));b=json.load(open(S+m+'-likely-rest.json'));F=a['files']
def same(p,s):
    try:return os.stat(R+p).st_size==s
    except OSError:return False
E={p for p,(s,w) in F.items() if same(p,s)};c=collections.Counter(int(F[p][1]//600000) for p in E);burst={k for k,n in c.items() if n>300}
print(m,'equal size',len(E),'bursts',[(time.strftime('%d %H:%M',time.localtime(k*600)),c[k]) for k in sorted(burst)][:14])
for p in list(F):
    if p in E and int(F[p][1]//600000) in burst: b['files'][p]=F.pop(p)
for n,x in(('own',a),('rest',b)): json.dump(x,open(S+f'{m}-likely-{n}.json','w'),ensure_ascii=False)
print('likely own now',len(F),round(sum(v[0] for v in F.values())/1e6,1),'MB; rest',len(b['files']))
