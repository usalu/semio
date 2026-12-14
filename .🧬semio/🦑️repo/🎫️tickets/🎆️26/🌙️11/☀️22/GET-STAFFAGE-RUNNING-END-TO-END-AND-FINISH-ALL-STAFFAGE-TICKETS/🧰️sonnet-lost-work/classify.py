import json,os,sys,hashlib,subprocess,difflib,datetime
R='/Users/ueli/Documents/semio'; G=sys.argv[1]
d=json.load(open(G+'/cand.json'))
HEADT=1797049569
def sha(p):
    try: return hashlib.sha256(open(p,'rb').read()).hexdigest()
    except: return None
rows=[]
for r in d:
    if not r['lost']: continue
    p=r['path']
    cands=[(os.path.getmtime(f'{R}/.cache/f/lost/{h}/{p}'),h) for h in r['lost']]
    om,h=max(cands); lp=f'{R}/.cache/f/lost/{h}/{p}'; ls=sha(lp)
    live=r['live']; head=r['headsha']
    lm=os.path.getmtime(R+'/'+p) if live else 0
    if live is None: c='live-gone'
    elif ls==live: c='already-restored'
    elif live==head: c='LOST' if om>HEADT else 'lost-older-than-HEAD'
    else: c='live-differs'
    ds=''
    if c=='live-differs' and not p.endswith('.json'):
        a=open(lp,errors='replace').read().splitlines(); b=open(R+'/'+p,errors='replace').read().splitlines()
        sm=difflib.SequenceMatcher(None,a,b,autojunk=False)
        ds=f'ratio={sm.ratio():.3f} lines {len(a)}->{len(b)}'
    rows.append(dict(path=p,cat=c,lost=h,lostsha=ls,live=live,head=head,lostm=om,livem=lm,ds=ds))
json.dump(rows,open(G+'/classified.json','w'),ensure_ascii=False)
import collections
print(collections.Counter(r['cat'] for r in rows))
f=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
sh=lambda p:p.replace('🎓️teaching/🏛️architecture/🧍️staffage/','S/').replace('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️','TK/')
for r in rows:
    if r['cat'] in('live-differs','lost-older-than-HEAD'): print(r['cat'],f(r['lostm']),f(r['livem']),r['ds'],sh(r['path'])[:110])
