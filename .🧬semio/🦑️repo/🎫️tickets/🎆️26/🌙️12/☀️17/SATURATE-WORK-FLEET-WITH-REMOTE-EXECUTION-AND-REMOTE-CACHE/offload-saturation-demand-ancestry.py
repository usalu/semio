"""📊️ Groups hub test, typecheck and cargo processes of the ps samples by the command that started their tree."""
import collections, glob, re, sys

def clean(text):
    text = text.encode("utf-8", "replace").decode("utf-8", "replace")
    text = re.sub(r"\S*/bun ", "bun ", text)
    return re.sub(r"/Users/ueli/(Documents/semio|\.local/share/semio)/", "", text)

totals = collections.defaultdict(lambda: [0.0, 0.0])
samples = sorted(glob.glob(sys.argv[1] + "/offload-saturation-ps-*.txt"))
for path in samples:
    table = {}
    for line in open(path, errors="replace"):
        f = line.split(None, 6)
        if len(f) == 7:
            table[f[0]] = (f[1], float(f[3]), int(f[4]) / 1024, f[6].strip())
    for pid, (parent, cpu, rss, command) in table.items():
        chain, node, seen = [], pid, set()
        while node in table and node not in seen:
            seen.add(node); chain.append(table[node][3]); node = table[node][0]
        root = None
        for c in reversed(chain):
            if re.search(r"(repo|\.ts) (test-file|fleet run|stage (cargo|test|typecheck)|test|typecheck|cargo|land|run|remote-execution|replica|mcp|exec|capacity)|remote-execution/\S+\.ts|SATURATE\S+\.(ts|py|sh)|^(bun|\S*/bun) test ", c) and not c.startswith("/bin/zsh"):
                root = c; break
        if root is None:
            continue
        m = re.search(r"((repo|script\.ts)? ?(test-file|fleet run --on=\S+ \S+|stage \w+|test|typecheck|cargo|land \w+|remote-execution \S+|replica \w+|mcp|exec|capacity \w+))\b|([\w.-]+SATURATE|offload-saturation[\w-]*\.\w+|cache-hits[\w-]*\.\w+)|(remote-execution/\S+?\.ts)|(bun test)", clean(root))
        key = m.group(0) if m else clean(root)[:80]
        totals[key][0] += cpu / 100; totals[key][1] += rss / 1024
print(f"mean of {len(samples)} samples: cores, RSS GB, command at the root of the process tree")
for key, (cpu, rss) in sorted(totals.items(), key=lambda kv: -kv[1][0])[:22]:
    print(f"{cpu / len(samples):6.2f} {rss / len(samples):6.2f}  {key[:110]}")
