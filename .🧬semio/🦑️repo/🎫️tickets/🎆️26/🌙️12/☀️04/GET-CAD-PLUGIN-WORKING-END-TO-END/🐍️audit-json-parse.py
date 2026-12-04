import json, os, sys
root = sys.argv[1]
total = 0; bad = []
for dp, dn, fn in os.walk(root):
    for f in fn:
        if f.endswith('.json'):
            total += 1
            p = os.path.join(dp, f)
            try:
                with open(p, encoding='utf-8') as fh:
                    json.load(fh)
            except Exception as e:
                bad.append((p, str(e)))
print("total_json", total)
print("failed", len(bad))
for p, e in bad: print(p, "::", e)
