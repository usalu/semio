"""H338: anatomy of the compile misses of the unit cache from the recorded lookups (read only).
Usage: python3 -I key-anatomy.py <lookups.jsonl>...   (this machine: .cache/b/r/m/u/y/lookups.1.jsonl lookups.jsonl)
Prints: outcomes, misses per frame shape (member of the root workspace / package directory compile / registry), and how many
compile misses have a twin of another shape (same crate, same source digest, same toolchain and profile arguments) and which
key components make the twin another key. `fleet status --json --section=fleet` carries the same comparison across origins (sections.fleet.keys)."""
import collections,json,sys

rows=[]
for path in sys.argv[1:]:
    for line in open(path,encoding="utf8"):
        try: rows.append(json.loads(line))
        except ValueError: pass

def shape(row):
    remap=row["values"].get("args.remap","")
    return "package-dir" if "@@semio-ws@@" in remap else ("member" if "@@semio-cwd@@=." in remap else "registry-or-other")

PROFILE=("args.codegen","args.features","args.target","args.edition","args.cfg","args.kind","args.unstable","args.lints")
profile=lambda row:tuple(row["values"].get(name) for name in PROFILE)
print("lookups",len(rows),dict(collections.Counter(row["outcome"] for row in rows)))
print("by shape",dict(collections.Counter((shape(row),row["outcome"]) for row in rows)))
groups=collections.defaultdict(list)
for row in rows:
    if not row["crate"].startswith("build"): groups[(row["crate"],row["components"].get("source"),row["components"].get("toolchain"),profile(row))].append(row)
misses=[row for row in rows if row["outcome"]=="miss" and not row["crate"].startswith("build")]
twin=collections.Counter()
for row in misses:
    other=next((o for o in groups[(row["crate"],row["components"].get("source"),row["components"].get("toolchain"),profile(row))] if o["key"]!=row["key"] and shape(o)!=shape(row)),None)
    if other is None: continue
    diff=frozenset(("extern" if name.startswith("extern:") else name) for name in set(other["components"])|set(row["components"]) if other["components"].get(name)!=row["components"].get(name))
    twin[diff]+=1
print("compile misses",len(misses),"with a twin of another shape",sum(twin.values()))
for diff,count in twin.most_common(6): print(" ",count,sorted(diff))
