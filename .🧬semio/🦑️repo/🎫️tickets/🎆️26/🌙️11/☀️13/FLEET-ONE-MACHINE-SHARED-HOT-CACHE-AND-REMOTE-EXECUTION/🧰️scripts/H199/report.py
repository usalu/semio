"""H199: prints one line per ran file of a proof jsonl (the proof copies named by the files list of the same order) with the names of the failing tests. usage: report.py <jsonl> <files-list> <tests-list>"""
import json,sys
out,files,tests=sys.argv[1:4]
fl=[l.strip() for l in open(files,encoding="utf8") if l.strip()];tl=[l.strip() for l in open(tests,encoding="utf8") if l.strip()]
name=dict(zip(fl,tl))
for l in open(out,encoding="utf8"):
    r=json.loads(l)
    if r.get("kind")!="ran":continue
    n=name.get(r["file"],r["file"]).split("🏗️build/")[-1][:60]
    fails=[x[7:110] for x in r.get("tail","").split("\n") if x.startswith("(fail)")]
    print(n,r["origin"],r["status"],"%s/%s"%(r.get("pass"),r.get("fail")),fails)
