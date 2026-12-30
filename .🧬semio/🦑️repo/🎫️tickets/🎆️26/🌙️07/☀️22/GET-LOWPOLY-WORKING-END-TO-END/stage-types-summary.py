"""📊️ Summarises a stage-types report by folder (page graph without repo tooling). Usage: stage-types-summary.py <report.json> [<rows shown per folder>]"""
import collections, json, sys
rows = [row for row in json.load(open(sys.argv[1])) if "🦑️repo" not in row["file"]]
count = collections.Counter(row["file"].split("/elements/")[-1].split("/")[0] if "/elements/" in row["file"] else "/".join(row["file"].split("/")[:3])[-40:] for row in rows)
print(len(rows), "page errors")
for name, total in count.most_common(15):
    print(total, name)
