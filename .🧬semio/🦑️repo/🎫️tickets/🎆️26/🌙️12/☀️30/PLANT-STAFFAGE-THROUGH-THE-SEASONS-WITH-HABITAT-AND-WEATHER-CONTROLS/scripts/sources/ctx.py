import json,glob,sys,re
root='/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation'
d_=sys.argv[1]; idx=json.load(open(d_+'/index.json'))
when=r'\b(January|February|March|April|May|June|July|August|September|October|November|December|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sept?|Oct|Nov|Dec)\b|Januar|Februar|März|\bMai\b|Juni|Juli|Oktober|Dezember|[Ss]pring|[Ss]ummer|[Aa]utumn|\b[Ff]all\b|[Ww]inter|Frühling|Frühjahr|Sommer|Herbst|\d{1,2}月'
kw={'flower':r'flower|bloom|blüh|blüte|catkin|cone|tassel','fruit':r'fruit|ripe|reif|seed|samen|cone|zapfen|frucht|berr|pod|aril|nut|hip|harvest','autumn':r'autumn|fall|herbst|colou?r|yellow|gold','leaf':r'lea[fv]|blatt|austrieb|foliage|shoot','grow':r'shoot|sprout|grow|emerg|sow|saat|cut back|divi|frond|crosier','rest':r'winter|rest|dormant|fertili|water','needle':r'needle|nadel|flush'}
def cat(s):
    if re.search('leaf-fall|autumn|frost|yellow',s): return 'autumn'
    if re.search('flower|tassel',s): return 'flower'
    if re.search('ripe|fruit|pods|berr|cones|seed-h|nutl|arils',s): return 'fruit'
    if re.search('rest',s): return 'rest'
    if 'leaf-out' in s or 'full-leaf' in s: return 'leaf'
    if 'needle' in s: return 'needle'
    return 'grow'
want=set(sys.argv[2].split(',')) if len(sys.argv)>2 else None
seen=set()
for p in sorted(glob.glob(root+'/*/🌱️habitat/🔣️.json')):
    n=p.split('/')[-3]
    if want and n not in want: continue
    d=json.load(open(p))['habitat']; R={r['id']:r for r in d['references']}
    for o in d['observations']:
        u=R.get(o.get('reference'),{}).get('url')
        if u not in idx or (n,o['stage'],u) in seen: continue
        seen.add((n,o['stage'],u))
        t=open(d_+'/'+idx[u]+'.txt').read()
        S=re.split(r'(?<=[.!?。])\s+|\n',t)
        k=kw[cat(o['stage'])]
        h=[s for s in S if re.search(k,s,re.I) and re.search(when,s) and len(s)<500 and not re.search(r'Retrieved|accessed|\^',s)]
        h=list(dict.fromkeys(h))[:3]
        print(f"## {n} {o['stage']} {o['from']}-{o['to']}: "+' / '.join(x.strip()[:220] for x in h))
