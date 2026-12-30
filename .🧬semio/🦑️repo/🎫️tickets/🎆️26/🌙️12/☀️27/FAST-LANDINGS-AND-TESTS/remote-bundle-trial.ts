/** 🛰️ Trial: does a worker need much longer for three test files of a stage than for one, when all lie in ONE request (one overlay)? Prints the seconds of each request and the machine. Usage: bun remote-bundle-trial.ts <stage> <file>... : runs the first file alone, then all together. */
import {homedir} from "node:os";
import {join} from "node:path";
const R="/Users/ueli/Documents/semio",B=join(R,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"),clock=()=>new Date().toTimeString().slice(0,8);
const {offloadCheckoutTestV1,checkoutTestMemoRootV1}=await import(join(B,"🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts")),{landChangesetV1}=await import(join(B,"🚉️land/🟦️.ts"));
const [stage,...files]=process.argv.slice(2),changeset=landChangesetV1(join(homedir(),".local/share/semio",stage!)),entries=changeset.entries.map((row:any)=>({path:row.path,op:row.op,...row.base?{base:row.base}:{},...row.after?{after:row.after}:{}})),bytes=new Map<string,Uint8Array>();
for(const row of changeset.entries as any[])if(row.after&&changeset.bytes.has(row.path))bytes.set(row.after,changeset.bytes.get(row.path)!);
for(const paths of [files.slice(0,1),files]){
 const begin=Date.now();let bounces=0,taken=0;
 for(;;){
  const answer=await offloadCheckoutTestV1({root:R,memoRoot:checkoutTestMemoRootV1(R),environment:{...process.env,SEMIO_WORKSPACE_ROOT:R},file:paths[0]!,overlay:{value:{entries,gate:{kind:"tests",paths}},bytes},budgetSeconds:900,language:"en",queue:bounces>0,queueMilliseconds:120000,claim:new Set(),signal:AbortSignal.timeout(480000-Math.min(400000,Date.now()-begin)),onStage:(name:string)=>{if(name==="EXECUTING")taken=Date.now();}} as never) as any;
  if(answer.kind==="local"&&["no-idle-machine","remote-failed-local-redo","infrastructure"].includes(answer.reason)&&++bounces<6&&Date.now()-begin<300000){console.log(clock(),paths.length,"file(s): not taken,",answer.reason,String(answer.detail).slice(0,150));await new Promise(next=>setTimeout(next,8000));continue;}
  console.log(clock(),paths.length,"file(s):",answer.kind,answer.origin??answer.reason,"| all",((Date.now()-begin)/1000).toFixed(1),"s | since a machine took it",taken?((Date.now()-taken)/1000).toFixed(1):"-","s | exit",answer.exitCode,"|",JSON.stringify((answer.result as any)?.results?.map?.((x:any)=>[x.status,x.milliseconds??x.seconds])??answer.detail??"").slice(0,260));break;
 }
}
process.exit(0);
