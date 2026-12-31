#!/usr/bin/env python3
"""⚖️ same-reds.py <result folder on live> <result folder of the stage>: compares the failed cases of two runs one by one, with every expected and received value. Only times, process numbers, temporary names and the frame of source lines are taken out. Exit 0: each case that is red with the stage is red on live with the same values; 1: something differs; 2: a file ran on one side only."""
import glob,os,re,sys
CLEAN=[(r"\x1b\[[0-9;]*m",""),(r" \[[\d.]+m?s\]$",""),(r"/(?:private/)?(?:var/folders|tmp)/\S+","<temporary>"),(r"bounded-mirrors/turn-\d+","bounded-mirrors/turn")]
def cases(path):
    """📋️ Each case with its state and the lines between it and the case before: the message, the differences, expected and received."""
    out,held={},[]
    for l in open(path,encoding="utf8",errors="replace").read().split("\n"):
        for a,b in CLEAN:l=re.sub(a,b,l)
        m=re.match(r"\((pass|fail|skip)\) (.*)",l)
        if m:out[m[2]]=(m[1],[x for x in held if re.match(r"error:|Expected|Received|[-+] |\s+(?:[-+] |\")",x) and "bun test v" not in x]);held=[]
        else:held.append(l)
    return out
def compare(live,stage):
    rows,worst=[],0
    for q in sorted(glob.glob(stage+"/*.log")):
        p=live+"/"+os.path.basename(q)
        if not os.path.isfile(p):continue
        a,b=cases(p),cases(q);name=next((l for l in open(q,encoding="utf8",errors="replace") if l.rstrip().endswith(".ts:")),"?").strip().split("host-capacity/")[-1]
        for c,(state,said) in b.items():
            if state!="fail" and a.get(c,("none",))[0]!="fail":continue
            other=a.get(c,("not run",[]));same=other==(state,said);rows.append((same,name,c,other,(state,said)));worst=max(worst,0 if same else 1)
    return rows,worst
def main(live,stage):
    rows,worst=compare(live,stage);missing=[os.path.basename(p) for p in glob.glob(live+"/*.log") if not os.path.isfile(stage+"/"+os.path.basename(p))]
    for same,name,c,a,b in rows:
        print("SAME     " if same else "DIFFERENT",name,"|",c[:150])
        if same:print("          both:"," ; ".join(x.strip() for x in b[1] if not x.startswith("error: expect"))[:420])
        else:print("  live :",a[0]," ; ".join(x.strip() for x in a[1])[:900]);print("  stage:",b[0]," ; ".join(x.strip() for x in b[1])[:900])
    print(f"{sum(r[0] for r in rows)} of {len(rows)} red cases the same");return 2 if missing or not rows else worst
def test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        for s,n,t in(("a",3276,"1.5ms"),("b",3276,"9ms"),("c",3277,"9ms")):os.makedirs(d+"/"+s);open(f"{d}/{s}/x.log","w").write(f"h\n\nhost-capacity/t.ts:\n(pass) one [{t}]\nerror: expect(received).toBe(expected)\nExpected: {n}\nReceived: 2457\n(fail) two [{t}]\n")
        assert compare(d+"/a",d+"/b")[1]==0 and compare(d+"/a",d+"/c")[1]==1 and len(compare(d+"/a",d+"/c")[0])==1;open(d+"/a/x.log","w").write("h\n\nhost-capacity/t.ts:\n(pass) one [1ms]\n(pass) two [1ms]\n");assert compare(d+"/a",d+"/b")[1]==1
    print("passes")
if __name__=="__main__":sys.exit(test() if sys.argv[1:]==["--test"] else main(*sys.argv[1:]) if len(sys.argv)==3 else __doc__)
