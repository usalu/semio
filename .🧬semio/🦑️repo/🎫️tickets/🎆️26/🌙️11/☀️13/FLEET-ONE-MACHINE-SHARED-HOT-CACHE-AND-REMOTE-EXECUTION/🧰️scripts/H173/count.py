import sys,re,collections
sys.path.insert(0,__file__.rsplit("/",1)[0])
from restarts import *
ev=events();cl={r:(closure(r),closure(r,False)) for r in ROLES}
by=collections.defaultdict(list)
for e in ev:by[e[1]].append(e)
for r,rows in by.items():
    day=[e for e in rows if e[0].startswith("2026-11-28")]
    full,stat=cl[r]
    def keep(e,s):
        for c in e[4]:
            if re.match(r'\+\d+$',c):return True
            if norm(c) in s:return True
        return False
    for label,sub in (("all",rows),("11-28",day)):
        k=sum(keep(e,stat) for e in sub);tot=len(sub)
        print(r,label,"restarts",tot,"still with static-only closure",k,"removed",tot-k)
    print("  span",rows[0][0],rows[-1][0])
    c=collections.Counter()
    for e in day:
        if not keep(e,stat):
            for x in e[4]:
                p=norm(x);k2=p.split("/📚️library/")[-1].split("/")
                c["/".join(k2[:3])]+=1
    print("  removed-by areas",c.most_common(8))
