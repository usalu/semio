"""🐍️ Independent oracle of the worker disk sweep: plays the language-agnostic fixture with the standard library only (`check`, prints every mismatch, exit 1 on one) or writes it (`generate`).
@see ../🧫️fixtures/🔣️.json
@see ../../🧬️schema/🔣️.json
"""
import itertools,json,os,sys
HERE=os.path.dirname(os.path.abspath(__file__))
FIXTURE_FILE=os.path.join(HERE,"..","🧫️fixtures","🔣️.json")
POLICY=json.load(open(os.path.join(HERE,"..","..","🧬️schema","🔣️.json"),encoding="utf-8"))["definitions"]["Policy"]["const"]
A="a"*64;B="b"*64;C="c"*64
GOOD="🧰️framework/🔨️x/Cargo.toml"
QUIET=POLICY["quietMilliseconds"];COOL=POLICY["cooldownMilliseconds"];MAXIMUM=POLICY["maximumAttempts"]

def key(text): return text.encode("utf-8")

def excluded(path):
    if not isinstance(path,str) or path=="" or path.startswith("/") or "\0" in path or "\\" in path: return True
    parts=path.split("/")
    if any(p in ("","..",".") or p in POLICY["excludedParts"] for p in parts): return True
    if any(path.startswith(x) for x in POLICY["excludedPrefixes"]): return True
    return parts[-1] not in POLICY["names"]

def verdict(c):
    if excluded(c["path"]): return "excluded"
    if c["ignored"]: return "ignored"
    if not (isinstance(c["coordinator"],str) and len(c["coordinator"])==64): return "no-coordinator"
    if c["worker"] is None: return "absent"
    if c["worker"]==c["coordinator"]: return "equal"
    if c["head"]!=c["coordinator"]: return "unregistered"
    if c["older"] is not True: return "unproven"
    if c["ageMilliseconds"] is None or c["ageMilliseconds"]<QUIET: return "recent"
    if c["attempts"]>=MAXIMUM: return "exhausted"
    if c["sinceMilliseconds"] is not None and c["sinceMilliseconds"]<COOL: return "cooling"
    return "republish"

def window(paths,cursor,count):
    rest=[p for p in paths if cursor is None or key(p)>key(cursor)]
    win=rest[:count]
    return win,(win[-1] if len(rest)>count else None)

def select(listed):
    seen=set();out=[]
    for p in listed:
        if p in seen or excluded(p): continue
        seen.add(p);out.append(p)
    return out

def base(**kw):
    c={"path":GOOD,"coordinator":A,"head":A,"worker":B,"ageMilliseconds":QUIET,"attempts":0,"sinceMilliseconds":None,"ignored":False,"older":True}
    c.update(kw);return c

def cases():
    out=[base(),base(worker=A),base(worker=None),base(coordinator=None),base(coordinator="other"),base(head=None),base(head=B),base(head=C),base(ignored=True),base(ageMilliseconds=QUIET-1),base(ageMilliseconds=None),base(ageMilliseconds=0)]
    out+=[base(attempts=MAXIMUM),base(attempts=MAXIMUM-1),base(attempts=MAXIMUM+5),base(sinceMilliseconds=COOL-1),base(sinceMilliseconds=COOL),base(sinceMilliseconds=0),base(attempts=1,sinceMilliseconds=COOL+1),base(older=False),base(older=False,ageMilliseconds=0),base(older=False,attempts=MAXIMUM),base(older=False,head=B),base(older=False,worker=A)]
    for path in ["Cargo.toml","a/Cargo.lock","a/package.json","a/📋️project.json","a/b/📋️project.json","a/Cargo.toml.bak","a/cargo.toml","a/node_modules/x/package.json","node_modules/package.json","a/target/Cargo.toml","a/target/debug/package.json",".git/x/Cargo.toml","a/.git/Cargo.toml",".cache/f/Cargo.toml","../Cargo.toml","a/../Cargo.toml","/a/Cargo.toml","a//Cargo.toml","","a/./Cargo.toml","a\\Cargo.toml","a/README.md","a/bun.lock","a/📋️build-owners.json"]:
        out.append(base(path=path))
    for ordered in itertools.product([A,B,None,"other"],[A,B,C,None],[A,B,None],[False],[True,False],[QUIET-1,QUIET,None],[0,MAXIMUM],[None,COOL-1]):
        out.append(base(coordinator=ordered[0],head=ordered[1],worker=ordered[2],ignored=ordered[3],older=ordered[4],ageMilliseconds=ordered[5],attempts=ordered[6],sinceMilliseconds=ordered[7]))
    return out

def window_cases():
    paths=[f"a/{n:02d}/Cargo.toml" for n in range(10)]
    unicode=["a/Cargo.toml","a/～/Cargo.toml","a/\U0001f9f0/Cargo.toml","a/\U0001f3e2/Cargo.toml","b/Cargo.toml"]
    unicode.sort(key=key)
    rows=[]
    for source in (paths,unicode,[]):
        for cursor in [None,*(source[:1]),*(source[-1:]),*(source[len(source)//2:len(source)//2+1]),"a/05","a/zz","",  "\U0001f9f0"]:
            for count in (1,2,3,5,10,11):
                win,nxt=window(source,cursor,count)
                rows.append({"paths":source,"cursor":cursor,"count":count,"window":win,"next":nxt})
    return rows

def select_cases():
    listed=[GOOD,GOOD,"a/Cargo.lock","a/node_modules/x/package.json","a/📋️project.json","x/y/target/Cargo.toml","a/README.md",".git/a/Cargo.toml","/etc/package.json","a/b/package.json","a/b/package.json","z/package.json"]
    return [{"listed":x,"selected":select(x)} for x in ([],[GOOD],listed,list(reversed(listed)),["a/Cargo.toml","b/Cargo.toml","a/Cargo.toml"],["a/\\Cargo.toml","a//Cargo.toml","a/package.json"])]

def build():
    return {"version":1,"cases":[{**c,"expected":verdict(c)} for c in cases()],"windowCases":window_cases(),"selectCases":select_cases()}

def check():
    fixture=json.load(open(FIXTURE_FILE,encoding="utf-8"));bad=0
    for row in fixture["cases"]:
        got=verdict({k:v for k,v in row.items() if k!="expected"})
        if got!=row["expected"]: bad+=1;print("verdict mismatch",json.dumps(row,ensure_ascii=False),got)
    for row in fixture["windowCases"]:
        got=window(row["paths"],row["cursor"],row["count"])
        if list(got)!=[row["window"],row["next"]]: bad+=1;print("window mismatch",json.dumps(row,ensure_ascii=False),got)
    for row in fixture["selectCases"]:
        if select(row["listed"])!=row["selected"]: bad+=1;print("select mismatch",json.dumps(row,ensure_ascii=False))
    print(f"{len(fixture['cases'])} verdict, {len(fixture['windowCases'])} window and {len(fixture['selectCases'])} select vectors, {bad} mismatches")
    return 1 if bad else 0

if __name__=="__main__":
    if len(sys.argv)>1 and sys.argv[1]=="generate":
        json.dump(build(),open(FIXTURE_FILE,"w",encoding="utf-8"),ensure_ascii=False,separators=(",",":"));open(FIXTURE_FILE,"a").write("\n");print("written",FIXTURE_FILE)
    else: sys.exit(check())
