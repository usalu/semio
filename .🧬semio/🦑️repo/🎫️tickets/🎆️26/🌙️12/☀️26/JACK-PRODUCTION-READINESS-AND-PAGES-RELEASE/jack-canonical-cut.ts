import assert from "node:assert/strict";
import {join,posix,relative} from "node:path";
import {readCompletedRepoRunV1} from "./repo-recorded-child";
import {stageRunTextV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/📖️texts/🟦️.ts";

const jackWorkspace="✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack";
const text=(name:Parameters<typeof stageRunTextV1>[1],values:Record<string,string>)=>stageRunTextV1("en",name,values);


type LockTreeCut=Readonly<{writes:readonly string[];deletes:readonly string[]}>;

/** 🧬 Requires the staged tree to contain exactly the authored preview and the reported lock changes. */
export function requireJackLockTreeCutV1(baseline:LockTreeCut,reported:LockTreeCut,candidate:LockTreeCut){
 for(const kind of ["writes","deletes"] as const){
  const wanted=[...new Set([...baseline[kind],...reported[kind]])].sort();
  assert.deepEqual([...candidate[kind]].sort(),wanted,"Unexpected canonical lock stage "+kind);
 }
}

/** 🧾 Requires a complete ordered workspace lock pass that staged the Jack lockfile. */
export function requireJackCanonicalTranscriptV1(log:string){
 const lines=log.split(/\r?\n/u);
 const verdicts=lines.flatMap((line,index)=>/^stage lock passed in \d+(?:\.\d+)? s$/u.test(line)?[index]:[]);
 assert.equal(verdicts.length,1,"Exactly one successful stage lock verdict required");
 const progress=lines.flatMap((line,index)=>{
  const row=/^\[stage\] \(([1-9]\d*)\/([1-9]\d*)\) locking (.+)$/u.exec(line);
  return row?[{ordinal:Number(row[1]),total:Number(row[2]),workspace:row[3]!,index}]:[];
 });
 const names=new Set(progress.map(row=>row.workspace));
 assert(progress.length>0&&names.size===progress.length&&names.has(jackWorkspace),"Full Jack lock workspace cohort required");
 const writes:string[]=[];
 for(const [index,row] of progress.entries()){
  assert(row.ordinal===index+1&&row.total===progress.length,"Incomplete canonical lock workspace sequence");
  const path=posix.join(row.workspace,"Cargo.lock");
  const staged=text("lock.staged",{path}),current=text("lock.current",{path});
  const receipts=lines.flatMap((line,at)=>line===staged||line===current?[at]:[]);
  assert(receipts.length===1&&receipts[0]!>progress.at(-1)!.index&&receipts[0]!<verdicts[0]!,"One completed lock receipt required for "+path);
  if(lines[receipts[0]!]===staged)writes.push(path);
  if(row.workspace===jackWorkspace)assert.equal(lines[receipts[0]!],staged,"Rebuilt Jack lock must be staged");
 }
 const deletes=lines.slice(progress.at(-1)!.index+1,verdicts[0]!).flatMap(line=>{
  const path=/^(.+): deletion staged \(its workspace is gone\)$/u.exec(line)?.[1];
  if(path===undefined)return [];
  assert(path.split("/").at(-1)==="Cargo.lock"&&!path.split("/").some(part=>!part||part==="."||part==="..")&&!path.includes("\\"),"Unexpected deleted Cargo lock path");
  return [path];
 });
 assert.equal(new Set(deletes).size,deletes.length,"Duplicate lock deletion receipt");
 return {writes,deletes} satisfies LockTreeCut;
}

/** 🪪 Reads a completed canonical lock run and proves the full Jack lock cohort. */
export async function requireCurrentJackCanonicalCutV1(root:string,ticket:string,id:string){
 const scope=relative(root,ticket);
 assert(scope&&!scope.startsWith(".."));
 const proof=await readCompletedRepoRunV1(root,id,["stage","lock",join(scope,"🗑️generated","lz")]);
 const changes=requireJackCanonicalTranscriptV1(proof.log);
 return {...proof,changes};
}
