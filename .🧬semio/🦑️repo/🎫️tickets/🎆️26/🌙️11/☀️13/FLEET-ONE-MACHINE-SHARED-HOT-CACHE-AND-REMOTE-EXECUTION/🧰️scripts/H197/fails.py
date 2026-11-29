"""usage: fails.py <json> [context-lines]: prints the failing test names and the error lines around them of one result json"""
import json,sys,re
j=json.load(open(sys.argv[1]));ctx=int(sys.argv[2]) if len(sys.argv)>2 else 3
r=(j["result"]["files"] or [{}])[0];lines=(r.get("tail") or "").split("\n")
shown=set()
for i,l in enumerate(lines):
    if "(fail)" in l or re.match(r"^(error|TypeError|ReferenceError|AssertionError|Expected|Received)",l.strip()) or "error:" in l[:12]:
        for k in range(max(0,i-ctx),min(len(lines),i+2)):
            if k not in shown: shown.add(k);print(lines[k][:300])
        print("..")
