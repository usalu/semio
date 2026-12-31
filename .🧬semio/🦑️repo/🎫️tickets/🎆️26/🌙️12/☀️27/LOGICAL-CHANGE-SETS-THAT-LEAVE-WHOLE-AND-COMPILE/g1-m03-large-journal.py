"""📏️ For the files of g1-m03 whose checksum the mesh read did not return: does a journal put of the same path name exactly the machine's size, and does live's file have it? Equal size is a hint, not a proof. Rewrites the state column of g1-m03-large-2026-12-31.tsv.
usage: nice -n 19 python3 -I g1-m03-large-journal.py"""
import collections,glob,json,os
here=os.path.dirname(os.path.abspath(__file__))+"/";live=here.split(".🧬semio/")[0];name=here+"g1-m03-large-2026-12-31.tsv"
rows=[line.rstrip("\n").split("\t") for line in open(name,encoding="utf8")];sizes={row[0]:int(row[1]) for row in rows};seen=collections.defaultdict(set)
for segment in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    origin=segment.split("/")[-3]
    for line in open(segment,encoding="utf8",errors="replace"):
        if '"put"' not in line:continue
        try:event=json.loads(line)
        except ValueError:continue
        path=event.get("path")
        if path in sizes and event.get("bytes")==sizes[path]:seen[path].add(origin)
for row in rows:
    if row[2].startswith("held"):continue
    path=row[0]
    try:same=os.path.getsize(live+path)==sizes[path]
    except OSError:same=None
    if seen[path]:row[2]="a journal holds this size ("+",".join(sorted(seen[path]))+")"+(", live has it too" if same else "")
    elif same:row[2]="live has this size, no journal put with it"
    else:row[2]="NOT secured, no journal and no live file of this size"+(" (missing on live)" if same is None else "")
open(name,"w",encoding="utf8").write("".join("\t".join(row)+"\n" for row in rows))
print(dict(collections.Counter(row[2].split(" (")[0] for row in rows)))
for row in rows:
    if row[2].startswith("NOT"):print(row[1],row[0][-110:])
