"""🧟️ Builds zombie-holder-stage: a process that has ended and only waits to be reaped no longer counts as the living holder of a record (memory grant, lease), in process/identity, TypeScript and MJS, joined by hand from g1-m03's text of 21 December into live's present one."""
import hashlib,json,os
R="/Users/ueli/Documents/semio/";N="🧰️framework/🔨️modules/🏃️process/🔖️identity/";M="/private/tmp/claude-501/s/336736877923/scratchpad/identity/m03/"+N;D=os.path.expanduser("~/.local/share/semio/zombie-holder-stage/");B={}
def cut(t,a,b,end=False):
    i=t.index(a);j=t.index(b,i);return t[i:j+(len(b) if end else 0)]
def put(p,*pairs):
    t=old=open(R+N+p,encoding="utf8").read()
    for a,b in pairs:assert t.count(a)==1,(p,t.count(a),a[:80]);t=t.replace(a,b)
    q=D+"tree/"+N+p;os.makedirs(os.path.dirname(q),exist_ok=True);open(q,"w",encoding="utf8").write(t);B[N+p]=hashlib.sha256(old.encode()).hexdigest()
for p,ret,end in(("🟦️.ts","  if (read === readProcessStartV1) return observedHolderAliveV1(identity, {platform, exists: processPidExistsV1, now: Date.now, observe: id => observeProcessV1(id, platform)});\n","\n/** 🪦️ Whether the process at `pid` has certainly ended"),("🟨️.mjs",None,None)):
    m=open(M+p,encoding="utf8").read();l=open(R+N+p,encoding="utf8").read();old=cut(l,"  if (read === readProcessStartV1) {\n    if (!processPidExistsV1(identity.pid)) return false;","    return alive;\n  }\n",True);line=next(x+"\n" for x in m.split("\n") if x.startswith("  if (read === readProcessStartV1) return observedHolderAliveV1("))
    if p=="🟦️.ts":
        head=cut(m,"/** 👁️ One observation of a pid","/** 🪦️ Whether the process at `pid` has certainly ended");tail=cut(m,"/** 🫀️ The verdict of one world on a recorded holder","\n}\n",True)
        a=cut(l,"/** 🫀️ Whether the holder a persisted record names by","\nconst aliveMemo");b=cut(m,"/** 🫀️ Whether the holder a persisted record names by","\nconst aliveMemo") if "\nconst aliveMemo" in m[m.index("/** 🫀️ Whether the holder a persisted record names by"):] else None
        i=m.index("/** 🫀️ Whether the holder a persisted record names by");b=m[i:m.index("\n}\n",i)+3]
        put(p,(old,line),(a,b),("const ALIVE_MEMO_MILLISECONDS = 2000;\n","const ALIVE_MEMO_MILLISECONDS = 2000;\n\n"+head+tail))
    else:
        blk=cut(m,"/** 🧟️ Whether a `ps` or `/proc` state names","/** 🫀️ The verdict of one world")+cut(m,"/** 🫀️ The verdict of one world","\n}\n",True);x=cut(l,"export function processRecordAliveV1(pid, startMs) {","\n}\n",True);y=cut(m,"export function processRecordAliveV1(pid, startMs, world) {","\n}\n",True)
        first=l[:l.index("\n")+1];assert first.startswith("import {spawnSync}")
        put(p,(old,line),(x,y+"\n"+blk),*([] if "readFileSync" in l else [(first,first+'import {readFileSync} from "node:fs";\n')]))
put("🟨️.d.mts",("export function processRecordAliveV1(pid: any, startMs: any): boolean;",'export function processRecordAliveV1(pid: any, startMs: any, world?: import("./🟦️.ts").ProcessLivenessWorldV1): boolean;'))
json.dump({"version":1,"id":"zombie-holder","lane":"agent","title":"A process that only waits to be reaped no longer holds a memory grant or a lease","after":[],"bases":B,"deletes":[]},open(D+"stage.json","w"),ensure_ascii=False,indent=1);print(len(B),"files")
