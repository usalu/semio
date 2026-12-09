import json,re,sys
tax=json.load(open("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json",encoding="utf8"))
block='''      "metadata": {
        "semio": {
          "execution": {
            "version": 1,
            "kind": "source"
          },
          "sourceInputObservation": "freshness"
        }
      },
'''
for k,c in tax["generatorContracts"].items():
    if not (c.get("target") or "").endswith(":graph-generate"): continue
    path=c["ownerPath"]+"/📋️project.json"
    text=open(path,encoding="utf8").read()
    i=text.index('    "graph-generate": {\n')
    j=text.index('\n      "executor": "repo:script",\n',i)+len('\n      "executor": "repo:script",\n')
    if '"metadata"' in text[i:text.index('\n    },\n',i)]: print("skip",path); continue
    text=text[:j]+block+text[j:]
    json.loads(text)
    open(path,"w",encoding="utf8").write(text); print("ok",path)
