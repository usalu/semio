"""🔬️ Splits the capture view's diagnostics into those the live view lacks and those it shares."""
import json,sys,collections
g=sys.argv[1]
c=json.load(open(g+'/check-capture.json'));l=json.load(open(g+'/check-live.json'))
key=lambda d:(d['file'],d['code'],d['message'])
lk=collections.Counter(map(key,l['found']))
new=[];old=[]
for d in c['found']:
    if lk[key(d)]>0: lk[key(d)]-=1; old.append(d)
    else: new.append(d)
print('capture',len(c['found']),'live',len(l['found']),'only-capture',len(new),'shared',len(old))
print('only capture codes',dict(collections.Counter(d['code'] for d in new)))
print('shared codes',dict(collections.Counter(d['code'] for d in old)))
def short(f): return f.replace('🧰️framework/','F/').replace('🛍️products/💻️os/🔨️modules/','os/').replace('📺️renderer/🧑‍🎨engine/🧱️elements/','E/')
for d in sorted(new if len(sys.argv)<3 else old,key=lambda d:d['file']): print(d['code'],short(d['file']),d['line'],d['message'][:230])
