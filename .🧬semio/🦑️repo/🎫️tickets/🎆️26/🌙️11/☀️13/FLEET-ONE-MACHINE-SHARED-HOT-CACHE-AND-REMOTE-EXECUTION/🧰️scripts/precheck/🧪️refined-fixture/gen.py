"""🧪 Stages P (inserts a line after line3), Q (appends a word to line3: the line merge refuses it next to P's insertion, the token merge accepts it) and W (brings `mergeRefinedV1` into the land: a merge file and a land file), all based on one live."""
import json,hashlib,os,shutil
H=os.path.dirname(os.path.abspath(__file__))
sha=lambda t:hashlib.sha256(t.encode()).hexdigest()
def put(f,t):
    os.makedirs(os.path.dirname(f),exist_ok=True);open(f,"w").write(t)
orig="".join("line%d\n"%i for i in range(1,11))
ls=orig.splitlines(True)
P=orig.replace("line3\n","line3\nins\n");Q=orig.replace("line3\n","line3 X\n")
live={"d/area/f.txt":orig}
stages={"P":{"d/area/f.txt":P},"Q":{"d/area/f.txt":Q},"W":{"d/🔀️merge/🟦️.ts":"export const mergeRefinedV1=1;\n","d/🚉️land/🟦️.ts":"import {mergeRefinedV1} from \"../🔀️merge/🟦️.ts\";\n"}}
for d in("P","Q","W","live"):shutil.rmtree(H+"/"+d,ignore_errors=True)
for p,t in live.items():put("%s/live/%s"%(H,p),t)
for st,files in stages.items():
    bases={}
    for p,t in files.items():
        b=live.get(p);bases[p]=sha(b) if b is not None else None
        if b is not None:put("%s/%s/base/%s"%(H,st,sha(b)),b)
        put("%s/%s/tree/%s"%(H,st,p),t)
    put("%s/%s/stage.json"%(H,st),json.dumps({"version":1,"id":st,"bases":bases},indent=1,ensure_ascii=False))
