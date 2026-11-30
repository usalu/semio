"""Independent oracle of the packed row round trip: reads rows as JSON, answers the sha256 of the compact UTF-8 text of every row (no key reordering, no ASCII escaping) and of the distinct rows, using nothing of the code under test."""
import hashlib,json,sys
def text(row):
    return json.dumps(row,separators=(",",":"),ensure_ascii=False)
rows=json.load(sys.stdin)
texts=[text(row) for row in rows]
seen={}
for at,value in enumerate(texts):
    seen.setdefault(value,at)
sys.stdout.write(json.dumps({"digests":[hashlib.sha256(value.encode("utf-8")).hexdigest() for value in texts],"distinct":len(seen),"firstOfEach":[seen[value] for value in texts]}))
