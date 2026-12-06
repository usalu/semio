import sys,os
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/"
SRC=sys.argv[1].rstrip("/")+"/"+P;DST=sys.argv[2].rstrip("/")+"/"+P
def rep(s,a,b,n=1):
    assert s.count(a)==n,(a[:70],s.count(a));return s.replace(a,b)
def rd(rel):return open(SRC+rel).read()
def wr(rel,text):
    os.makedirs(os.path.dirname(DST+rel),exist_ok=True);open(DST+rel,"w").write(text)
A="⛓️chain/🧮️apply/"
s=rd(A+"🟦️.ts")
s=rep(s,'import {spawnSync} from "node:child_process";\n','')
s=rep(s,'import {existsSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";\nimport {tmpdir} from "node:os";\n','import {existsSync,readFileSync,statSync} from "node:fs";\n')
s=rep(s,"landHashV1,landHunkV1,landMergeGitV1,readLandPolicyV1","landHashV1,landMergeV1,readLandPolicyV1")
a=s.index("/** 🔀️ The merge of `keepGoing`");b=s.index("\n};\n",a)+4
s=s[:a]+'''/** 🔀️ The merge of `keepGoing`: a three-way merge that keeps every change of both sides and resolves a group both sides changed in the same tokens in favour of the staged side (`mergeFavouringOursV1`, no external tool).
 * @see ../../../../../../../🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts */
export const stageChainFavourMergeV1:LandMergeV1=mergeFavouringOursV1;
'''+s[b:]
s=rep(s,'from "../../../🟦️.ts";','from "../../../🟦️.ts";\nimport {mergeFavouringOursV1} from "../../../../../../🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts";')
s=rep(s,"request.merge??landMergeGitV1","request.merge??landMergeV1")
s=rep(s,'if(request.source.keepGoing!==true||key==="chain.merge-unavailable")throw','if(request.source.keepGoing!==true)throw')
s=rep(s,'   if(result===undefined){forced("chain.merge-unavailable");continue;}\n','')
old=s[s.index("   if(result.conflicts>0){"):s.index("   row.bytes=result.merged;")]
new='''   if(result.outcome==="conflict"){const hunk=result.hunks[0]??{line:0,ours:0,theirs:0},favoured=request.source.keepGoing===true?favour(fresh?new Uint8Array():new Uint8Array(readFileSync(copy!)),content,row.bytes!):undefined,mixed=favoured===undefined||favoured.outcome==="conflict"?undefined:favoured.merged;forced("chain.conflict",{line:hunk.line,staged:hunk.ours,live:hunk.theirs,count:result.hunks.length},mixed);continue;}
'''
s=s.replace(old,new)
wr(A+"🟦️.ts",s)
t=rd(A+"🧪️tests/🟦️.ts")
t=rep(t,',"chain.deleted-changed","chain.merge-unavailable"] as const',',"chain.deleted-changed"] as const')
wr(A+"🧪️tests/🟦️.ts",t)
x=rd("📖️texts/🔣️.json")
x=rep(x,'''    "chain.merge-unavailable": {
      "en": "Chain refused at stage {stage}: {path} needs a three-way merge and git merge-file is not available",
      "de": "Kette abgelehnt bei Stage {stage}: {path} braucht eine Drei-Wege-Zusammenführung, und git merge-file ist nicht verfügbar"
    },
''','')
wr("📖️texts/🔣️.json",x)
print("ok")
