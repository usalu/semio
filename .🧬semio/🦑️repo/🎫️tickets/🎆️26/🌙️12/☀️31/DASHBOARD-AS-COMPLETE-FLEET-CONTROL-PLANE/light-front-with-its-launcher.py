#!/usr/bin/env python3
"""🧪️ Lays `the-light-front-with-its-launcher-CHECK-ONLY-stage`: stage A of the light front plus the unchanged launcher files with live's exact text. In a linked test copy those files are links, so they would load live's front instead of the stage's. Never lands."""
import hashlib,json,os,shutil
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");n="the-light-front-with-its-launcher-CHECK-ONLY-stage"
if os.path.exists(S+n):shutil.rmtree(S+n)
shutil.copytree(S+"the-light-front-is-the-only-way-stage",S+n);d=json.load(open(S+n+"/stage.json",encoding="utf8"))
d["id"]=n;d["title"]="check only, never lands: the light front with the launcher files of live as files of their own"
M="🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/";F=M+"🪶️front/"
for p in(F+"🔀️exchange/🟦️.ts",F+"🔀️exchange/🧪️tests/🟦️.test.ts",F+"🔀️exchange/🧪️tests/👶️launcher.ts",F+"🤝️protocol/🟦️.ts",M+"🚪️gateway/⏳️early/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🚨️policy/🧭️entrypoints/🟦️.ts"):
    q=S+n+"/tree/"+p
    if os.path.exists(q):print("in A already",p[-40:]);continue
    b=open(L+p,"rb").read();os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"wb").write(b);d["bases"][p]=hashlib.sha256(b).hexdigest()
json.dump(d,open(S+n+"/stage.json","w",encoding="utf8"),ensure_ascii=False,indent=1);print("laid",len(d["bases"]),"files")
