"""Independent CPython oracle of implementation ids: reads `<components.json> <vectors.json> <out.json>` where components.json is the declared languages table, vectors.json a list of component digest vectors, and writes for every vector the implementation id of every language (SHA-256 of the canonical JSON of the sorted [component, digest] pairs the language uses)."""
import hashlib, json, sys

def canon(v): return json.dumps(v, separators=(",", ":"), ensure_ascii=False)

languages = json.load(open(sys.argv[1]))
vectors = json.load(open(sys.argv[2]))
out = []
for vector in vectors:
    row = {}
    for language, used in sorted(languages.items()):
        pairs = [[name, vector[name]] for name in sorted(used, key=lambda s: [ord(c) for c in s])]
        row[language] = hashlib.sha256(canon(pairs).encode("utf-8")).hexdigest()
    out.append(row)
json.dump(out, open(sys.argv[3], "w"))
