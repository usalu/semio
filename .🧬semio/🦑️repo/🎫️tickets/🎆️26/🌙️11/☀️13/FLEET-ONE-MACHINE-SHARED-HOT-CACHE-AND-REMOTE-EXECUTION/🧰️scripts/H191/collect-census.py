"""H191: collects the mismatch lines of the census runs into an override map (file -> environment of its owning Vitest config). usage: collect-census.py <out.json> <run.jsonl>..."""
import json,re,sys
out={};seen=set()
for run in sys.argv[2:]:
    for l in open(run,encoding="utf8"):
        r=json.loads(l)
        if r.get("kind")!="ran":continue
        part=re.search(r"CENSUS-PART (\d)",r["tail"])
        if part:seen.add(part.group(1))
        for m in re.finditer(r"(?m)^(?:error: )?(node|dom|browser)>(node|dom|browser) (\S.*)$",r["tail"]):out[m.group(3)]=m.group(2)
json.dump(out,open(sys.argv[1],"w"),ensure_ascii=False,indent=1)
print(len(out),"overrides, parts",sorted(seen))
