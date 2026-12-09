import json,glob,datetime,collections,pickle
J='/Users/ueli/Library/Caches/semio/repo/440cffa5563d/journal/'
ev=collections.defaultdict(list)
for f in sorted(glob.glob(J+'*.log')):
    for l in open(f,encoding='utf8',errors='replace'):
        try: o=json.loads(l)
        except: continue
        for r in o.get('r',[]):
            if len(r)>=3 and r[0] in('m','a','d','c','r','w'):
                ev[r[2]].append((o['t']/1000,r[0]))
pickle.dump(dict(ev),open('journal.pkl','wb'))
print(len(ev))
import itertools
print(list(itertools.islice(((k,v[:3]) for k,v in ev.items() if 'land/🔬️gates' in k),3)))
kinds=collections.Counter(k for v in ev.values() for t,k in v);print(kinds)
