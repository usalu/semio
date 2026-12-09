import pickle,json,os,glob,datetime,collections
ev=pickle.load(open('journal.pkl','rb'))
RB='/Users/ueli/.l-H403/3f08bbea4d32/rollback/'
FM=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M:%S')
# landing write times per dir
tmpt=collections.defaultdict(list)
for p,v in ev.items():
    b=os.path.basename(p)
    if b.startswith('.land-') or '.land-' in b:
        for t,k in v: tmpt[os.path.dirname(p)].append(t)
def is_land(p,t):
    return any(abs(t-x)<4 for x in tmpt.get(os.path.dirname(p),[]))
lo=datetime.datetime(2026,12,7,12,51).timestamp()
import sys
for d in sorted(glob.glob(RB+'*'),key=os.path.getmtime):
    rj=json.load(open(d+'/rollback.json'));t=rj['atMs']/1000
    if t<lo: continue
    for e in rj['entries']:
        p=e['path']
        if p not in ev: continue
        direct=[(tt,k) for tt,k in ev[p] if tt<t-1 and not is_land(p,tt)]
        land=[(tt,k) for tt,k in ev[p] if is_land(p,tt)]
        if direct or len(land)>1:
            print(FM(t),rj['id'][:10],p.replace('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/','B/')[-60:],'direct:',[FM(x[0])[6:] for x in direct],'landwrites:',[FM(x[0])[6:] for x in land])
