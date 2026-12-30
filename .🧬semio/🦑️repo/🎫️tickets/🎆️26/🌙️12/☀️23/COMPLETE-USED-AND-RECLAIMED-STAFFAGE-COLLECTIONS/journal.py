"""📓️ Prints the structured results of all staffage workflows of this session, newest last: `python3 journal.py [skip]`."""
import glob, json, os, sys
rows = []
for file in glob.glob("/Users/ueli/.claude/projects/-Users-ueli-Documents-semio/b69b249a-665d-4f5f-8b58-455b031137ca/subagents/workflows/*/journal.jsonl"):
    for line in open(file):
        entry = json.loads(line)
        if entry.get("type") == "result": rows.append((os.path.basename(os.path.dirname(file))[-3:], json.dumps(entry.get("result"), ensure_ascii=False)))
for lane, text in rows: print(lane, text[:1500])
