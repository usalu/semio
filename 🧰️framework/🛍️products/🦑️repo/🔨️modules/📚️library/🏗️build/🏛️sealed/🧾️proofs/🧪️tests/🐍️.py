"""🐍️ Oracle: the files each kernel of one publication still has to parse, by set difference over (path, hash)."""
import json, sys

seen, parsed = set(), []
for kernel in json.load(open(sys.argv[1], encoding="utf-8"))["kernels"]:
    parsed.append([path for path, digest in kernel if (path, digest) not in seen])
    seen.update((path, digest) for path, digest in kernel)
print(json.dumps(parsed))
