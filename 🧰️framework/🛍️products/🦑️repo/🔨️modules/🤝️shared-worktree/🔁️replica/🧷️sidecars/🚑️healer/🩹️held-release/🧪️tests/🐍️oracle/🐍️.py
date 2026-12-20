"""🐍️ Independent oracle of the held release verdict: plays the language-agnostic fixture with the standard library only (`check`, prints every mismatch, exit 1 on one) or writes it (`generate`).
@see ../🧫️fixtures/🔣️.json
@see ../../🧬️schema/🔣️.json
"""
import itertools,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE_FILE=os.path.join(HERE,"..","🧫️fixtures","🔣️.json")
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
A="a"*64;B="b"*64;C="c"*64
GOOD="🧰️framework/🔨️x/🟦️.ts"

def excluded(path):
    if not isinstance(path,str) or path=="" or path.startswith("/") or "\0" in path or "\\" in path: return True
    parts=path.split("/")
    if any(p in ("","..",".") for p in parts): return True
    name=parts[-1]
    return name in POLICY["excludedNames"] or any(name.endswith(x) for x in POLICY["excludedSuffixes"]) or any(path.startswith(x) for x in POLICY["excludedPrefixes"])

def verdict(c):
    if c["operation"]!="put": return "not-put"
    if excluded(c["path"]): return "excluded"
    if c["ignored"]: return "ignored"
    if c["head"] is None: return "no-head"
    if c["current"]==c["sha256"]: return "applied"
    if c["current"]!=c["head"]: return "head-moved"
    if c["superseded"]: return "superseded"
    if c["event"]=="reassert": return "reassert"
    if c["event"]=="missing": return "no-event"
    if c["blob"]!="ok": return "no-blob"
    if c["sender"]=="changed": return "sender-changed"
    return "defer" if c["sender"]=="unknown" else "release"

def base(**kw):
    c={"operation":"put","path":GOOD,"sha256":B,"head":A,"current":A,"blob":"ok","sender":"has","event":"edit","superseded":False,"ignored":False}
    c.update(kw);return c

def cases():
    out=[base(),base(sender="unknown"),base(sender="changed"),base(blob="missing"),base(event="reassert"),base(event="missing"),base(event="reassert",blob="missing"),base(event="missing",superseded=True),base(superseded=True),base(ignored=True),base(operation="delete"),base(operation="link")]
    out+=[base(current=B),base(current=C),base(current=None),base(current="other"),base(head=None,current=None),base(head=None,current=A),base(head=B,current=B),base(head=A,current=A,sha256=A)]
    for path in ["Cargo.lock","a/b/Cargo.lock","a/bun.lock","a/x.lock","a/bun.lockb","a/package-lock.json","a/go.sum",".git/objects/aa","a/.git/x",".cache/f/x","../x","a/../x","/etc/x","a//b","","a/.","a\\b","a/.gitignore","a/lockfile.ts","a/Cargo.lock.md","a/locks/x.ts"]: out.append(base(path=path))
    for ordered in itertools.product(["has","changed","unknown"],["ok","missing"],[False,True],[A,B,C,"other",None],["edit","reassert","missing"]):
        out.append(base(sender=ordered[0],blob=ordered[1],superseded=ordered[2],current=ordered[3],event=ordered[4]))
    return out

def restore_verdict(c):
    if excluded(c["path"]): return "excluded"
    if c["ignored"]: return "ignored"
    if isinstance(c["current"],str) and c["current"]!="other" and c["current"]!=c["sha256"]:
        if c["latest"]: return "republish"
        return "restored" if c["current"]==c["newer"] else "moved"
    if c["newer"] is None: return "no-newer"
    if c["current"]!=c["sha256"]: return "moved"
    if not c["latest"]: return "superseded"
    if c["newerPut"]=="coordinator": return "intended"
    if c["newerPut"]!="ok": return "no-newer"
    if c["older"]!="ok": return "not-older"
    return "restore" if c["blob"]=="ok" else "no-blob"

def restore_base(**kw):
    c={"path":GOOD,"sha256":A,"newer":B,"current":A,"latest":True,"newerPut":"ok","older":"ok","blob":"ok","ignored":False}
    c.update(kw);return c

def restore_cases():
    out=[restore_base(),restore_base(current=B),restore_base(current=C),restore_base(current=None),restore_base(current="other"),restore_base(newer=None),restore_base(ignored=True)]
    for path in ["Cargo.lock","a/x.lock",".git/x",".cache/f/x","../x","/x","a//b"]: out.append(restore_base(path=path))
    for ordered in itertools.product([A,B,C,None,"other"],[True,False],["ok","missing","coordinator"],["ok","missing"],["ok","missing"],[B,None]):
        out.append(restore_base(current=ordered[0],latest=ordered[1],newerPut=ordered[2],older=ordered[3],blob=ordered[4],newer=ordered[5]))
    return out

def blind_verdict(c):
    if excluded(c["path"]): return "excluded"
    if c["ignored"]: return "ignored"
    if not isinstance(c["current"],str) or c["current"]=="other" or c["current"]==c["sha256"]: return "applied"
    if not c["latest"]: return "superseded"
    if c["newerPut"]=="missing": return "no-newer"
    if c["older"]!="ok": return "not-older"
    return "republish"

def blind_base(**kw):
    c={"path":GOOD,"sha256":A,"current":B,"latest":True,"newerPut":"coordinator","older":"ok","ignored":False}
    c.update(kw);return c

def blind_cases():
    out=[blind_base(),blind_base(current=A),blind_base(current=None),blind_base(current="other"),blind_base(ignored=True)]
    for path in ["Cargo.lock","a/x.lock",".git/x",".cache/f/x","../x","/x","a//b"]: out.append(blind_base(path=path))
    for ordered in itertools.product([A,B,C,None,"other"],[True,False],["ok","missing","coordinator"],["ok","missing"]):
        out.append(blind_base(current=ordered[0],latest=ordered[1],newerPut=ordered[2],older=ordered[3]))
    return out

def generate():
    rows=[dict(c,expected=verdict(c)) for c in cases()]
    json.dump({"version":1,"cases":rows,"restoreCases":[dict(c,expected=restore_verdict(c)) for c in restore_cases()],"blindCases":[dict(c,expected=blind_verdict(c)) for c in blind_cases()]},open(FIXTURE_FILE,"w",encoding="utf-8"),ensure_ascii=False,indent=1);open(FIXTURE_FILE,"a").write("\n")

def check():
    bad=0
    for i,c in enumerate(json.load(open(FIXTURE_FILE,encoding="utf-8"))["cases"]):
        got=verdict({k:v for k,v in c.items() if k!="expected"})
        if got!=c["expected"]: bad+=1;print("mismatch",i,got,c)
    for i,c in enumerate(json.load(open(FIXTURE_FILE,encoding="utf-8"))["restoreCases"]):
        got=restore_verdict({k:v for k,v in c.items() if k!="expected"})
        if got!=c["expected"]: bad+=1;print("restore mismatch",i,got,c)
    for i,c in enumerate(json.load(open(FIXTURE_FILE,encoding="utf-8"))["blindCases"]):
        got=blind_verdict({k:v for k,v in c.items() if k!="expected"})
        if got!=c["expected"]: bad+=1;print("blind mismatch",i,got,c)
    print("mismatches",bad);return 1 if bad else 0

if __name__=="__main__":
    if len(sys.argv)>1 and sys.argv[1]=="generate": generate()
    else: sys.exit(check())
