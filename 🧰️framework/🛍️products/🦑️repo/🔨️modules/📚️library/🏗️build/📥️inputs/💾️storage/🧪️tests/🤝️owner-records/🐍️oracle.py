import json,re,sys
rows=json.load(sys.stdin)
pattern=re.compile(rows["pattern"])
print(json.dumps([bool(pattern.search(p)) for p in rows["paths"]]))
