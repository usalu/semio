#!/usr/bin/env python3
"""🧰️ starts-tools.py <stage>...: whether a landing makes machines run readiness stages again: the files a stage brings against the declared inputs of each stage of the readiness role (its schema on live, `Stages`), as read there now. Exit 0: the stage `tools` stays as it is; 1: `tools` would run again on every machine; 2: the plan itself changes (the schema of the role), judge it by hand. NOT seen: inputs a stage works out while it runs (source roots, locks, native sources), and a failed stage that is retried anyway."""
import json,os,sys
S=os.path.expanduser("~/.local/share/semio/");L=os.path.expanduser("~/Documents/semio/");R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json"
plan=json.load(open(L+R,encoding="utf8"))["definitions"]["Stages"]["const"];worst=0
for s in sys.argv[1:]:
    new=json.load(open(S+s+"/tree/"+R,encoding="utf8"))["definitions"]["Stages"]["const"] if os.path.isfile(S+s+"/tree/"+R) else plan
    b=set(json.load(open(S+s+"/stage.json"))["bases"]);hit={r["name"]:sorted(b&set(r["inputs"])) for r in plan if b&set(r["inputs"])};code=1 if "tools" in hit else 2 if new!=plan else 0;worst=max(worst,code)
    print(("RUNS tools AGAIN","THE PLAN CHANGES","tools stays")[{1:0,2:1,0:2}[code]],s,*(f"{n}: {', '.join(p[-60:] for p in ps)}" for n,ps in hit.items()),sep=" | ")
sys.exit(worst)
