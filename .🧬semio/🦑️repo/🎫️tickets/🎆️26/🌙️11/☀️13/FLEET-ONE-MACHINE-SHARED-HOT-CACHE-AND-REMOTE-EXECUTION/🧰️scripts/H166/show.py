"""H157: summarize an offload-proof JSONL; with --tail NAME print the failing tail."""
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1],encoding="utf8")]
tail=sys.argv[2] if len(sys.argv)>2 else None
for r in rows:
    name=r["file"].split("/proof/")[-1][-75:]
    print(r["kind"],r.get("status"),"pass",r.get("pass"),"fail",r.get("fail"),r.get("origin"),name,(r.get("detail") or r.get("reason") or "")[:200])
    if tail and tail in r["file"]: print((r.get("tail") or r.get("error") or "")[-6000:])
