"""👁️ Independent model of the memory held by the descendants of one process: a breadth-first walk over a process table that never counts the root, answering null when the root is gone."""
import json,os
fixture=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),"🔣️.json"),encoding="utf8"))
def descendants(rows,root):
    if root not in {r[0] for r in rows}: return None
    found,queue,kb=set(),[root],0
    while queue:
        at=queue.pop(0)
        for pid,parent,rss in rows:
            if parent==at and pid not in found and pid!=root:
                found.add(pid);kb+=rss;queue.append(pid)
    return kb//1024
print(json.dumps({c["name"]:descendants(c["rows"],c["root"]) for c in fixture["cases"]}))
