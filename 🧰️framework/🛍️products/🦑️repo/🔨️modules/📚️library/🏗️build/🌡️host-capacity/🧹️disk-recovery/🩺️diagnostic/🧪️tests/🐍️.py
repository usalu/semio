import json,sys

def expected(rows,count,named):
    held=[r for r in rows if r["bytes"]>0]
    held.sort(key=lambda r:(-r["bytes"],r["id"]))
    top=held[:count]
    return [r["id"] for r in top]+[r["id"] for r in held[count:] if r["id"] in named]

print(json.dumps([expected(c["rows"],c["count"],c["named"]) for c in json.load(open(sys.argv[1]))["cases"]]))
