#!/usr/bin/env python3
"""🖥️ macs.py | test: which Macs there are and which of them can be asked, from the store's `origins` and never from a list by hand: on 1 January 2027 `own-texts.py` had asked fifteen Macs for a day and a half, all answered, and g1-m01, where somebody worked, was not among them. `asked()` gives the short names (m01); `left_out()` each other one with its reason, and `said()` the line every check prints beside its answer. A Mac without a record for SILENT hours is left out by name; one that is silent for less is asked and then stops the check when it does not answer. A Mac named in MUST (one a line, a remark after `#`) is asked however long it is silent, and so stops everything until it answers or its line is taken out: g1-m21 would have slid to "silent" in the night of 1 January 2027 with the most unsent texts of all (coordinating session, 19:44). A Mac that hangs on every read, though its sync is off, is left out while a line of HANG lets it rest: `m06 | until 2027-01-02 12:00 | coordinating session, <when>: <why>`; never one of MUST, never without an end, at most twelve hours ahead (2 January 2027, 05:16: g1-m06 held up every landing). Its secured texts go on counting, and `still-off.py` goes on asking whether its sync is off.
@see own-texts.py, receivers-have.py"""
import glob,json,os,re,sys,time
O="/Users/Shared/semio-store/v1/origins/";SILENT=6;MUST=os.path.expanduser("~/.local/share/semio/fast-landings/must-answer.txt")
def must(file=None):
    """📌️ The Macs that have to answer. A list that is there and cannot be read stops with an error, it is never an empty one."""
    return {l.split("#",1)[0].strip() for l in open(file or MUST,encoding="utf8") if l.split("#",1)[0].strip()} if os.path.lexists(file or MUST) else set()
HANG=os.path.expanduser("~/.local/share/semio/fast-landings/hanging-macs.txt")
def hanging(text=None,now=None,need=None):
    """🪢️ The Macs that rest by a valid line, each with its reason."""
    need=must() if need is None else need;now=now or time.time();out={}
    if text is None:text=open(HANG,encoding="utf8").read() if os.path.lexists(HANG) else ""
    for l in text.split("\n"):
        p=[x.strip() for x in l.split("|")]
        if len(p)!=3 or not re.fullmatch(r"m\d\d",p[0]) or p[0] in need or not p[1].startswith("until ") or not p[2].startswith("coordinating session") or len(p[2])<50:continue
        try:end=time.mktime(time.strptime(p[1][6:],"%Y-%m-%d %H:%M"))
        except ValueError:continue
        if now<end<=now+43200:out[p[0]]=p[2]
    return out
def switched_off(text):
    """⏻️ The Macs a line of off-macs.txt names, beside the ten that have been off since 1 January 2027."""
    return tuple(sorted({"m02","m03","m06","m08","m11","m12","m17","m20","m21","m22"}|{l.split("#",1)[0].strip() for l in text.split("\n") if re.fullmatch(r"m\d\d",l.split("#",1)[0].strip())}))
OFFLIST=os.path.expanduser("~/.local/share/semio/fast-landings/off-macs.txt");OFF=switched_off(open(OFFLIST,encoding="utf8").read() if os.path.lexists(OFFLIST) else "")
def wide(path):
    """🛡️ Files for which every Mac is asked as before, whoever rests: the sync, the guard, and what decides whether a Mac is ready."""
    return any(x in path.replace("\ufe0f","") for x in("/🔁replica/","🛡warden","/🚦ready/"))
ALSO=os.path.expanduser("~/.local/share/semio/fast-landings/asked-though-off.txt")
def also(file=None):
    """🗣️ Switched-off Macs that are asked all the same, one a line: their list by sum is not made yet, so the secured copies do not say everything (worker-readiness, 2 January 2027, 11:24). One that does not answer stops nobody, it is named."""
    return {l.split("#",1)[0].strip() for l in open(file or ALSO,encoding="utf8") if re.fullmatch(r"m\d\d",l.split("#",1)[0].strip())} if os.path.lexists(file or ALSO) else set()
def to_ask(paths):
    """🎯️ The Macs asked for their texts of these paths: those that send, or all for a path of `wide`. The Macs of OFF receive nothing; their own texts are known from the secured copies (coordinating session, 2 January 2027, 05:20)."""
    return asked() if any(map(wide,paths)) else sorted((must()-set(OFF))|also())
def look(root=O,now=None):
    """📇️ Every Mac of the store to the hours since its last record, None when it has none."""
    out={}
    for d in sorted(glob.glob(root+"g1-m*/")):
        m=os.path.basename(d[:-1])[3:]
        if not re.fullmatch(r"m\d\d",m):continue
        try:out[m]=max(0,((now or time.time())-json.load(open(d+"attest.json",encoding="utf8"))["wallMs"]/1000)/3600)
        except(OSError,ValueError,KeyError,TypeError):out[m]=None
    return out
def asked(seen=None,need=None):
    need=must() if need is None else need;rest=hanging(need=need) if seen is None else {};seen=seen or look();return [m for m,h in seen.items() if m not in rest and (m in need or h is not None and h<SILENT)]+sorted(need-set(seen))
def left_out(seen=None,need=None):
    need=must() if need is None else need;rest=hanging(need=need) if seen is None else {};return {m:"hangs, rests by the coordinating session's word" if m in rest else "no record" if h is None else f"silent for {h:.0f} h" for m,h in (seen or look()).items() if m not in need and (m in rest or h is None or h>=SILENT)}
def said(seen=None,need=None):
    o=left_out(seen,need);return f"MACS ASKED {len(asked(seen,need))} of {len(seen or look())} in the store; NOT ASKED: "+(", ".join(f"g1-{m} ({w})" for m,w in o.items()) or "nobody")
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        for m,w in(("g1-m01",9e6),("g1-m05",9e6-3600e3*7),("g1-m07",9e6-3600e3*2),("g1-m09",None),("g1-server",9e6)):
            os.makedirs(f"{d}/{m}")
            if w is not None:json.dump({"wallMs":w+1e9},open(f"{d}/{m}/attest.json","w"))
        s=look(d+"/",1e6+9e3);assert asked(s,{"m05","m09"})==["m01","m05","m07","m09"] and left_out(s,{"m05"})=={"m09":"no record"} and asked(s,{"m33"})[-1]=="m33";open(d+"/must","w").write("# x\nm21 # why\n\n");assert must(d+"/must")=={"m21"} and must(d+"/none")==set() and asked(s,set())==["m01","m07"] and left_out(s,set())=={"m05":"silent for 7 h","m09":"no record"} and said(s,set())=="MACS ASKED 2 of 4 in the store; NOT ASKED: g1-m05 (silent for 7 h), g1-m09 (no record)",said(s)
    assert "m15" in switched_off("# x\nm15 # why\nm1\n") and len(switched_off(""))==10
    assert also("/nowhere")==set();assert wide("a/🤝️shared-worktree/🔁️replica/x.ts") and wide("a/🛡️warden-hold/x") and wide("a/🚦️ready/b/🟦️.ts") and not wide("a/🔌️plugin/🦀️.rs") and not (set(to_ask(["a"]))-also())&set(OFF)
    w="coordinating session, 2 January 2027, 05:20: it hangs on every read";l=lambda *p:" | ".join(p);e=lambda s:"until "+time.strftime("%Y-%m-%d %H:%M",time.localtime(1e9+s));assert hanging(l("m06",e(3600),w),1e9,set())=={"m06":w} and hanging("",1e9,set())=={}
    for bad in(l("m06",e(3600),w)+" | x",l("m06",e(-60),w),l("m06",e(50000),w),l("m06",e(3600),"fast-landings: "+w),l("m06",e(3600),"coordinating session"),l("m6",e(3600),w),l("m06","until noon",w)):assert hanging(bad,1e9,set())=={},bad
    assert hanging(l("m07",e(3600),w),1e9,{"m07"})=={}
    print("all good")
def only_hanging(line,rest):
    """🧩️ Whether the last line of exposed-before-a-landing.py is incomplete for nobody but resting Macs, with no file unknown."""
    m=re.search(r"silent though running: ([^;]*); files not known: 0$",line.strip());names=set(re.findall(r"g1-(m\d\d)",m[1])) if m else set();return bool(names) and names<=set(rest)
if __name__=="__main__":
    if sys.argv[1:]==["test"]:
        t="NOT COMPLETE, THIS IS NO YES: silent though running: g1-m06; files not known: 0";assert only_hanging(t,{"m06":1}) and not only_hanging(t,{}) and not only_hanging(t.replace("m06;","m06, g1-m07;"),{"m06":1}) and not only_hanging(t[:-1]+"2",{"m06":1}) and not only_hanging("nobody exposed",{"m06":1});test()
    elif sys.argv[1:2]==["only-hanging"]:
        ok=only_hanging(sys.argv[2],hanging());print("exposed lines: incomplete only for a Mac that rests by the coordinating session's word" if ok else "exposed lines: incomplete");sys.exit(0 if ok else 1)
    elif sys.argv[1:2]==["to-ask"]:print(",".join("g1-"+m for m in to_ask(json.load(open(os.path.expanduser("~/.local/share/semio/")+sys.argv[2]+"/stage.json",encoding="utf8"))["bases"])))
    else:print(said())
