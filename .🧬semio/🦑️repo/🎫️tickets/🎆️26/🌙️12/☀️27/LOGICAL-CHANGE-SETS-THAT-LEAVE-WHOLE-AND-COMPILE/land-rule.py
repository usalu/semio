"""🌙️ When a stage of ticket notes may land by itself (agreed with the main session, 30 December): between 01:00 and 05:00; by day only when every file belongs to a ticket that more than one machine wrote to in the last three days, or when a round of its machine takes over 180 s, or, on g1-m15 and g1-m03, while either has 20 or more files waiting (coordinating session, 31 December, 06:30). Always: at most 100 files, one landing per round of the slowest sender and ten minutes apart at least, nothing while a sending machine has over 300 entries to take in. Of 2,024 notes brought in on 30 December nobody but the author touched one.
Usage: python3 -I land-rule.py --test | --shared"""
import collections,glob,os,re,sys,time
O="/Users/Shared/semio-store/v1/origins/"
def ticket(p):
    x=p.split("/");return "/".join(x[:7]) if len(x)>7 and "🎫️tickets" in x else None
def why_not(files,hour,turn,shared,last,slowest,behind,relieved=False):
    if not 0<len(files)<=100:return "over 100 files" if files else "empty"
    if behind:return "a machine still takes in"
    if last is not None and last<=max(600,slowest):return "too soon after the last landing"
    if relieved or 1<=hour<5 or turn is not None and turn>180:return None
    if all(ticket(p) in shared for p in files):return None
    return "waits for the night"
def shared(days=3):
    W=collections.defaultdict(set);since=(time.time()-days*86400)*1000
    for f in glob.glob(O+"*/segments/*.jsonl"):
        m=f.split("/")[-3]
        if "/._" in f or m.endswith("-server") or os.path.getmtime(f)*1000<since:continue
        for l in open(f,encoding="utf8",errors="replace"):
            if "🎫️tickets/" not in l:continue
            i=l.find('"path":"');t=ticket(l[i+8:l.find('"',i+8)]);w=l[l.find('"hlc":"')+7:][:13]
            if t and w.isdigit() and int(w)>since:W[t].add(m)
    return {t for t,m in W.items() if len(m)>1}
def test():
    a=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/";s={a+"BIM"};one,two=a+"BIM/n.md",a+"ENERGY/n.md";base=dict(files=[two],hour=14,turn=90,shared=s,last=None,slowest=100,behind={});c=lambda **k:why_not(**{**base,**k})
    assert ticket(one)==a+"BIM" and ticket("s/a.ts") is None
    assert c()=="waits for the night";assert c(hour=0)=="waits for the night";assert c(hour=5)=="waits for the night"
    for h in(1,2,3,4):assert c(hour=h) is None,h
    assert c(files=[one]) is None;assert c(files=[one,two])=="waits for the night"
    assert c(turn=181) is None;assert c(turn=180)=="waits for the night";assert c(turn=None)=="waits for the night"
    for k in(dict(hour=2),dict(files=[one]),dict(turn=300)):
        assert c(**{**k,"behind":{"m21":301}})=="a machine still takes in";assert c(**{**k,"last":600})=="too soon after the last landing";assert c(**{**k,"last":601}) is None;assert c(**{**k,"last":700,"slowest":700})=="too soon after the last landing"
        assert c(**{**k,"files":(k.get("files") or [two])*101})=="over 100 files"
    assert c(files=[])=="empty";assert c(relieved=True) is None and c(relieved=True,behind={"m21":301})=="a machine still takes in" and c(relieved=True,last=600)=="too soon after the last landing" and c(relieved=True,files=[two]*101)=="over 100 files";print("33 cases pass")
if "--test" in sys.argv:test()
elif "--shared" in sys.argv:[print(t[-90:]) for t in sorted(shared())]
