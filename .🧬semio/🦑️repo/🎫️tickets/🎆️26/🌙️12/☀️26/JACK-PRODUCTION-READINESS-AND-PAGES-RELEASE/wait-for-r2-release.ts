import {requireCurrentJackCanonicalCutV1} from "./jack-canonical-cut";
import assert from "node:assert/strict";
import {readFile,readdir,realpath} from "node:fs/promises";
import {join,relative,resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {preparePersistentPhysicalLockV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/🟦️.ts";
import {readCompletedRepoRunV1,runRecordedRepoV1} from "./repo-recorded-child";
import {releaseRunId} from "./release-run-cut";
import {currentCancellationArgsV1} from "./current-cancellation-cut";
import {currentEditorArgsV1} from "./editor-release-source";

type Run=Readonly<{id:string;command:string;state:string;exitCode?:number;startedAtMs:number;finishedAtMs?:number}>;

/** 🧭 Selects direct canonical lock runs completed after the confirmed failed attempt. */
export function canonicalR2CandidatesV1(rows:readonly Run[],failed:Run,command:string){
 assert.equal(failed.command,command);
 assert.equal(failed.state,"failed");
 assert(Number.isSafeInteger(failed.exitCode)&&failed.exitCode!>0);
 assert(Number.isSafeInteger(failed.finishedAtMs)&&failed.finishedAtMs!>=failed.startedAtMs);
 return rows.filter(row=>row.command===command&&releaseRunId.test(row.id)&&row.id!==failed.id&&Number.isSafeInteger(row.startedAtMs)&&row.startedAtMs>=failed.finishedAtMs!&&row.state==="finished"&&row.exitCode===0&&Number.isSafeInteger(row.finishedAtMs)&&row.finishedAtMs!>=row.startedAtMs)
  .sort((a,b)=>a.finishedAtMs!-b.finishedAtMs!||a.id.localeCompare(b.id));
}

/** 🧾 Selects a completed same-command retry after its original owner stopped. */
export function nativeR2SuccessorV1(rows:readonly Run[],original:Run,command:string){
 assert.equal(original.command,command);
 assert(["abandoned","failed","cancelled"].includes(original.state),original.id);
 if(original.state!=="abandoned")assert(Number.isSafeInteger(original.exitCode)&&original.exitCode!>0,original.id);
 assert(Number.isSafeInteger(original.finishedAtMs)&&original.finishedAtMs!>=original.startedAtMs,original.id);
 return rows.filter(row=>row.command===command&&releaseRunId.test(row.id)&&Number.isSafeInteger(row.startedAtMs)&&row.startedAtMs>=original.finishedAtMs!&&row.state==="finished"&&row.exitCode===0&&Number.isSafeInteger(row.finishedAtMs)&&row.finishedAtMs!>=row.startedAtMs)
  .sort((a,b)=>b.finishedAtMs!-a.finishedAtMs!||b.id.localeCompare(a.id))[0];
}

async function main(){
 const [failedId,targetArgument,cancellation,editor,selector,mode,...extra]=process.argv.slice(2);
 assert(failedId&&targetArgument&&cancellation&&editor&&selector&&(mode===undefined||mode==="--check")&&extra.length===0);
 for(const id of [failedId,cancellation,editor,selector])assert.match(id,releaseRunId);
 const root=await realpath(process.cwd()),ticket=await realpath(import.meta.dirname),target=await realpath(resolve(targetArgument)),scope=relative(root,ticket);
 assert(scope&&!scope.startsWith("..")&&await realpath(resolve(ticket,"../../../../../../.."))===root);
 const runs=join(root,".cache/f/runs"),lockArgs=["stage","lock",join(scope,"🗑️generated","lz")],command=["repo",...lockArgs].join(" ");
 const record=async(id:string)=>JSON.parse(await readFile(join(runs,id,"run.json"),"utf8")) as Run;
 const failed=await record(failedId);assert.equal(failed.id,failedId);
 const enumerate=async()=>{
  const rows:Run[]=[];
  for(const id of await readdir(runs)){
   if(!releaseRunId.test(id)||id.slice(0,19)<failedId.slice(0,19))continue;
   const row=await record(id).catch(error=>{if(error.code==="ENOENT")return undefined;throw error});
   if(row?.id===id)rows.push(row);
  }
  return rows;
 };
 const native=async(id:string,args:readonly string[],rows:readonly Run[])=>{
  const original=rows.find(row=>row.id===id)??await record(id);
  const prefix=new TextDecoder().decode(Buffer.from(["repo",...args].join(" ")).subarray(0,200),{stream:true});
  assert.equal(original.id,id);assert.equal(original.command,prefix);
  if(original.state==="running"||original.state==="finished"&&original.exitCode===0)return id;
  const successor=nativeR2SuccessorV1(rows,original,prefix);
  if(successor)await readCompletedRepoRunV1(root,successor.id,args);
  return successor?.id;
 };
 const snapshot=async()=>{
  const rows=await enumerate(),candidates=canonicalR2CandidatesV1(rows,failed,command);
  const editorArgs=currentEditorArgsV1(root,ticket);
  const [cancelRun,editorRun]=await Promise.all([native(cancellation,currentCancellationArgsV1(root,ticket),rows),native(editor,editorArgs,rows)]);
  return {candidates,cancelRun,editorRun};
 };
 if(mode==="--check"){console.log(JSON.stringify({failed:failedId,...await snapshot()}));return}
 const stop=new AbortController(),interrupt=()=>stop.abort(),hold=preparePersistentPhysicalLockV1(join(ticket,"🗑️generated","jack-before-site-wait.l"));
 try{
  assert(hold.tryLock("exclusive"),"Recovery waiter already active");process.once("SIGINT",interrupt);process.once("SIGTERM",interrupt);
  for(;;){
   hold.verify();stop.signal.throwIfAborted();
   const {candidates:[canonical],cancelRun,editorRun}=await snapshot();
   if(canonical&&cancelRun&&editorRun){
    const proof=await requireCurrentJackCanonicalCutV1(root,ticket,canonical.id);
    assert.deepEqual(await record(failedId),failed);
    hold.verify();
    const result=await runRecordedRepoV1(root,["tools","exec","--light","bun","--",join(scope,"before-site-recovery.ts"),proof.record.id,target,cancelRun,editorRun,selector],stop.signal);
    console.log(JSON.stringify({canonical:canonical.id,recovery:result.record.id}));
    return;
   }
   console.log(canonical?"Waiting for authenticated native test successors.":"Waiting for successful canonical Jack Cargo locks.");
   await delay(20000,undefined,{signal:stop.signal});
  }
 }finally{process.removeListener("SIGINT",interrupt);process.removeListener("SIGTERM",interrupt);hold.close()}
}

if(import.meta.main)await main();
