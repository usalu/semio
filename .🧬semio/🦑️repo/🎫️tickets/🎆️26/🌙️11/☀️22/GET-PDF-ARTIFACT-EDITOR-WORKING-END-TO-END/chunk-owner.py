"""🧵️ Names the declared owners a refused distribution chunk contains and summarises its modules."""
import json,re,sys
from collections import Counter
log,layout=sys.argv[1:]
facts=json.loads(max(re.findall(r'^error: Unowned or ambiguous distribution chunk: (\{.*\})$',open(log).read(),re.M),key=len))
rows=json.load(open(layout))["chunks"]
print("facade",facts["facadeModuleId"],"modules",len(facts["moduleIds"]))
for r in rows:
    if r["kind"]=="module": print("OWNER" if r["source"] in facts["moduleIds"] else "  no ",r["output"],r["source"])
print(Counter("/".join(m.split("/")[:6]) for m in facts["moduleIds"]).most_common(25))
