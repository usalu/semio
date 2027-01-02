#!/usr/bin/env python3
"""🖥️ macs.py | test: which Macs there are and which of them can be asked, from the store's `origins` and never from a list by hand: on 1 January 2027 `own-texts.py` had asked fifteen Macs for a day and a half, all answered, and g1-m01, where somebody worked, was not among them. `asked()` gives the short names (m01); `left_out()` each other one with its reason, and `said()` the line every check prints beside its answer. A Mac without a record for SILENT hours is left out by name; one that is silent for less is asked and then stops the check when it does not answer. A Mac named in MUST (one a line, a remark after `#`) is asked however long it is silent, and so stops everything until it answers or its line is taken out: g1-m21 would have slid to "silent" in the night of 1 January 2027 with the most unsent texts of all (coordinating session, 19:44).
@see own-texts.py, receivers-have.py"""
import glob,json,os,re,sys,time
O="/Users/Shared/semio-store/v1/origins/";SILENT=6;MUST=os.path.expanduser("~/.local/share/semio/fast-landings/must-answer.txt")
def must(file=None):
    """📌️ The Macs that have to answer. A list that is there and cannot be read stops with an error, it is never an empty one."""
    return {l.split("#",1)[0].strip() for l in open(file or MUST,encoding="utf8") if l.split("#",1)[0].strip()} if os.path.lexists(file or MUST) else set()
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
    need=must() if need is None else need;seen=seen or look();return [m for m,h in seen.items() if m in need or h is not None and h<SILENT]+sorted(need-set(seen))
def left_out(seen=None,need=None):
    need=must() if need is None else need;return {m:"no record" if h is None else f"silent for {h:.0f} h" for m,h in (seen or look()).items() if m not in need and (h is None or h>=SILENT)}
def said(seen=None,need=None):
    seen=seen or look();o=left_out(seen,need);return f"MACS ASKED {len(asked(seen,need))} of {len(seen)} in the store; NOT ASKED: "+(", ".join(f"g1-{m} ({w})" for m,w in o.items()) or "nobody")
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        for m,w in(("g1-m01",9e6),("g1-m05",9e6-3600e3*7),("g1-m07",9e6-3600e3*2),("g1-m09",None),("g1-server",9e6)):
            os.makedirs(f"{d}/{m}")
            if w is not None:json.dump({"wallMs":w+1e9},open(f"{d}/{m}/attest.json","w"))
        s=look(d+"/",1e6+9e3);assert asked(s,{"m05","m09"})==["m01","m05","m07","m09"] and left_out(s,{"m05"})=={"m09":"no record"} and asked(s,{"m33"})[-1]=="m33";open(d+"/must","w").write("# x\nm21 # why\n\n");assert must(d+"/must")=={"m21"} and must(d+"/none")==set() and asked(s,set())==["m01","m07"] and left_out(s,set())=={"m05":"silent for 7 h","m09":"no record"} and said(s,set())=="MACS ASKED 2 of 4 in the store; NOT ASKED: g1-m05 (silent for 7 h), g1-m09 (no record)",said(s)
    print("all good")
if __name__=="__main__":test() if sys.argv[1:]==["test"] else print(said())
