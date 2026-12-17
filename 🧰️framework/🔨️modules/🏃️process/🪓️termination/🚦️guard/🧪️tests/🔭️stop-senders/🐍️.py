#!/usr/bin/env python3
"""Independent oracle of the stop-sender law: a source is flagged when a code line (not a comment) names a stop or continue signal and the text holds a process signal sender. Usage: oracle.py <schema.json> samples <fixture.json> | oracle.py <schema.json> scan < NUL-separated paths"""
import json,re,sys
law=json.load(open(sys.argv[1],encoding="utf8"))["definitions"]["Law"]["const"]
tokens=[re.compile(t) for t in law["tokens"]];senders=[re.compile(t) for t in law["senders"]]
def flagged(text):
    code="\n".join(l for l in text.split("\n") if not any(l.strip().startswith(p) for p in law["commentPrefixes"]))
    return any(t.search(code) for t in tokens) and any(s.search(text) for s in senders)
if sys.argv[2]=="samples":
    print(json.dumps([flagged(s["text"]) for s in json.load(open(sys.argv[3],encoding="utf8"))["samples"]]))
else:
    out=[]
    for path in sys.stdin.buffer.read().decode("utf8").split("\0"):
        if not path:continue
        try:
            if flagged(open(path,encoding="utf8").read()):out.append(path)
        except (OSError,UnicodeDecodeError):pass
    print(json.dumps(out,ensure_ascii=False))
