import sys
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/"
SRC=sys.argv[1].rstrip("/")+"/"+P;DST=sys.argv[2].rstrip("/")+"/"+P
import os
def rd(rel):return open(SRC+rel).read()
def wr(rel,text):
    os.makedirs(os.path.dirname(DST+rel),exist_ok=True);open(DST+rel,"w").write(text)
def rep(s,a,b,n=1):
    assert s.count(a)==n,(a[:70],s.count(a));return s.replace(a,b)
s=rd("🟦️.ts")
s=rep(s,'import {spawnSync} from "node:child_process";\n','')
s=rep(s,"mkdirSync,mkdtempSync,openSync","mkdirSync,openSync");s=rep(s,"import {homedir,tmpdir} from","import {homedir} from")
s=rep(s,'import {importKeysV1} from "../🔬️typecheck/🟦️.ts";','import {importKeysV1} from "../🔬️typecheck/🟦️.ts";\nimport {mergeRefinedV1,type MergeRefinedV1} from "../../../🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts";')
a=s.index("/** 🔀️ A three-way text merge:");b=s.index("/** 🔎️ Where a three-way merge conflicts")
s=s[:a]+'''/** 🔀️ A three-way text merge with a typed outcome: `clean`, `refined` (the two sides changed disjoint token ranges of lines they both touched, so the merge went below the line) or `conflict` with the hunks that stay unmerged.
 * @see ../../../🤝️shared-worktree/🔁️replica/🔀️merge/🟦️.ts */
export type LandMergeV1=(base:Uint8Array,ours:Uint8Array,theirs:Uint8Array)=>MergeRefinedV1;

/** 🔌️ The default merge: the in-house line merge refined token by token (`mergeRefinedV1`), which spawns nothing, reads and writes nothing in any repository, and agrees with `git merge-file` on every clean merge. */
export const landMergeV1:LandMergeV1=mergeRefinedV1;

'''+s[b:]
s=rep(s,"/** 🔎️ Where a three-way merge conflicts: the first conflicting hunk (1-based line of its opening marker, and how many staged and live lines it holds) and how many hunks conflict. */","/** 🔎️ Where a three-way merge conflicts: the first conflicting hunk (the 1-based line of the merged text where the sides differ, and how many staged and live lines it holds) and how many hunks conflict. */")
a=s.index("/** 🔎️ Names the first conflicting hunk of merged text");b=s.index("/** 🟰️ Drops every new file")
s=s[:a]+s[b:]
a=s.index("/** 🔁️ Rebases moved writes");e=s.index("\n}\n",a)+3
s=s[:a]+'''/** 🔁️ Rebases moved writes onto the live version by a three-way merge of (their base, our staged content, the live content); a new file of a chain (the stage names predecessors in `after`) that differs from the live file merges against an empty base; what merges (clean, or refined below the line when the sides changed disjoint tokens) gets the live hash as its new base and the `refined` paths are reported so a land can be audited, the rest stays a problem and a conflict names its first hunk. */
export function landRebaseV1(root:string,directory:string,changeset:LandChangesetV1,problems:readonly LandBaseProblemV1[],merge:LandMergeV1=landMergeV1):Readonly<{changeset:LandChangesetV1;merged:readonly string[];refined:readonly string[];remaining:readonly LandBaseProblemV1[];hunks:ReadonlyMap<string,LandHunkV1>}>{
 const entries=new Map(changeset.entries.map(entry=>[entry.path,entry])),bytes=new Map(changeset.bytes),merged:string[]=[],refined:string[]=[],remaining:LandBaseProblemV1[]=[],hunks=new Map<string,LandHunkV1>(),chained=(changeset.stage.after??[]).length>0;
 for(const problem of problems){
  const entry=entries.get(problem.path)!,fresh=problem.kind==="exists"&&chained,known=entry.base!==null&&existsSync(join(directory,"base",entry.base));
  if(!(problem.kind==="stale"||fresh)||entry.op!=="write"||problem.live===null||!(fresh||known)){remaining.push(problem);continue;}
  const result=merge(fresh?new Uint8Array():readFileSync(join(directory,"base",entry.base!)),bytes.get(entry.path)!,readFileSync(resolve(root,entry.path)));
  if(result.outcome==="conflict"){remaining.push(problem);if(result.hunks.length)hunks.set(problem.path,{line:result.hunks[0]!.line,staged:result.hunks[0]!.ours,live:result.hunks[0]!.theirs,count:result.hunks.length});continue;}
  const after=landHashV1(result.merged);
  entries.set(entry.path,{...entry,base:problem.live,after});bytes.set(entry.path,result.merged);merged.push(entry.path);
  if(result.outcome==="refined")refined.push(entry.path);
 }
 return {changeset:Object.freeze({stage:changeset.stage,entries:Object.freeze([...entries.values()]),bytes}),merged,refined,remaining,hunks};
}
'''+s[e:]
wr("🟦️.ts",s)

f=rd("🧭️flow/🟦️.ts")
f=rep(f,"landMergeGitV1","landMergeV1",2)
f=rep(f,"deferred?:readonly string[]}>;","deferred?:readonly string[];refined?:readonly string[]}>;")
f=rep(f,'...deferred.length?{deferred:[...deferred]}:{},...extra','...deferred.length?{deferred:[...deferred]}:{},...refined.length?{refined:[...refined]}:{},...extra')
f=rep(f,"const deferred:string[]=[];","const deferred:string[]=[],refined:string[]=[];")
f=rep(f,"landSettleBasesV1(root,request.directory,changeset,request.options.rebase,ports.merge??landMergeV1,notice,language):{changeset,problems:[]},problems=settled.problems;\n  changeset=settled.changeset;","landSettleBasesV1(root,request.directory,changeset,request.options.rebase,ports.merge??landMergeV1,notice,language):{changeset,problems:[],refined:[]},problems=settled.problems;\n  changeset=settled.changeset;refined.push(...settled.refined);")
f=rep(f,"problems:readonly LandBaseProblemV1[]}>{","problems:readonly LandBaseProblemV1[];refined:readonly string[]}>{")
f=rep(f,"let problems=present.remaining,settled=present.changeset;","let problems=present.remaining,settled=present.changeset,refined:readonly string[]=[];")
f=rep(f,"  settled=rebased.changeset;problems=[...rebased.remaining,...chained];","  settled=rebased.changeset;problems=[...rebased.remaining,...chained];refined=rebased.refined;")
f=rep(f,'  for(const path of rebased.merged)notice(landTextV1(language,"rebase.merged",{path}));\n  if(rebased.unavailable)notice(landTextV1(language,"rebase.unavailable",{reason:"git merge-file"}));','  for(const path of rebased.merged)notice(landTextV1(language,rebased.refined.includes(path)?"rebase.refined":"rebase.merged",{path}));')
f=rep(f,'else if(problem.kind==="stale"&&!rebased.unavailable)notice','else if(problem.kind==="stale")notice')
f=rep(f," return {changeset:settled,problems};"," return {changeset:settled,problems,refined};")
wr("🧭️flow/🟦️.ts",f)
b=rd("🧺️batch/🟦️.ts")
b=rep(b,"landMergeGitV1","landMergeV1",2)
b=rep(b,"ancestors:ReadonlySet<number>}>;","ancestors:ReadonlySet<number>;refined:readonly string[]}>;")
b=rep(b,"const row={index,changeset,after:needs,ancestors};","const row={index,changeset,after:needs,ancestors,refined:settled.refined};")
b=rep(b,"for(const member of accepted)rows[member.index]={...final!,id:member.changeset.stage.id,","for(const member of accepted)rows[member.index]={...final!,id:member.changeset.stage.id,...member.refined.length?{refined:[...member.refined]}:{},")
wr("🧺️batch/🟦️.ts",b)
print("ok")

t=rd("📖️texts/🔣️.json")
t=rep(t,'''    "rebase.unavailable": {
      "en": "No 3-way merge available: {reason}",
      "de": "Keine 3-Wege-Zusammenführung verfügbar: {reason}"
    },
''','')
t=rep(t,'''    "rebase.conflict": {''','''    "rebase.refined": {
      "en": "Rebased {path} onto the live version, token by token: both sides changed disjoint words of the same lines (verified by the gates before it lands)",
      "de": "{path} Wort für Wort auf die Live-Version übertragen: beide Seiten änderten verschiedene Wörter derselben Zeilen (die Prüfungen laufen vor dem Landen)"
    },
    "rebase.conflict": {''')
wr("📖️texts/🔣️.json",t)
s=rd("🧬️schema/🔣️.json")
s=rep(s,'''        "deferred": {"type": "array", "items": {"type": "string"}}
      }
    },
    "BatchResult": {''','''        "deferred": {"type": "array", "items": {"type": "string"}},
        "refined": {"description": "The paths whose rebase onto the moved live tree went below the line: both sides changed disjoint tokens of lines they both touched, which a line merge refuses. Present only when there are some, so a land can be audited; the gates verified the merged bytes before they were applied.", "type": "array", "items": {"type": "string"}}
      }
    },
    "BatchResult": {''')
wr("🧬️schema/🔣️.json",s)
t=rd("🧪️tests/🟦️.ts")
t=rep(t,"landMergeGitV1,landRebaseV1,","landMergeV1,")
t=rep(t,"row.rebase,landMergeGitV1,","row.rebase,landMergeV1,")
t=rep(t,'''
 const unavailable=landRebaseV1(conflict.root,conflict.stage,landChangesetV1(conflict.stage,conflict.limits),landBaseProblemsV1(conflict.root,landChangesetV1(conflict.stage,conflict.limits)),()=>undefined);
 expect(unavailable.unavailable).toBe(true);''','')
wr("🧪️tests/🟦️.ts",t)
s=rd("🧪️tests/🌊️drift/🟦️.ts")
s=rep(s,'import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";','import {landResultProblemsV1,landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";')
s=rep(s,"const mini=(directory:string,maximum:number=policy.rechecks.maximum)=>{","const mini=(directory:string,maximum:number=policy.rechecks.maximum,text:{first:string;mine:string}={first:FIRST,mine:MINE})=>{")
s=rep(s,'write(root,"lib/a.ts",FIRST);write(root,"lib/b.ts"','write(root,"lib/a.ts",text.first);write(root,"lib/b.ts"')
s=rep(s,'write(join(stage,"tree"),"lib/a.ts",MINE);','write(join(stage,"tree"),"lib/a.ts",text.mine);')
s=s.rstrip("\n")+open("/Users/ueli/semio-wave-sp/1205/WM1/drift-tests.ts.part").read()
wr("🧪️tests/🌊️drift/🟦️.ts",s)
print("ok")
