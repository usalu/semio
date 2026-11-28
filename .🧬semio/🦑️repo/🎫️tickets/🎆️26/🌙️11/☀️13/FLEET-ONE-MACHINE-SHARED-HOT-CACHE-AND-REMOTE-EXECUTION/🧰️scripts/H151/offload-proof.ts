/** H151 (from H141, H128): runs proof test files through the real runner on idle fleet workers only (never locally). Resumable: appends one JSON row per file.
 * usage: bun offload-census.ts <out.jsonl> <budget-seconds> <parallel> [preload] < files */
import {appendFileSync,existsSync,readFileSync} from "node:fs";
import {createTestFileRemoteV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🌐️remote/🟦️.ts";
const [out,budget,parallel]=[process.argv[2]!,Number(process.argv[3]),Number(process.argv[4])];
const root="/Users/ueli/Documents/semio",files=readFileSync(0,"utf8").split("\n").map(l=>l.trim()).filter(Boolean);
const done=new Set(existsSync(out)?readFileSync(out,"utf8").split("\n").filter(Boolean).map(l=>JSON.parse(l)).filter(r=>r.kind==="ran").map(r=>r.file):[]);
const todo=files.filter(f=>!done.has(f));
const remote=await createTestFileRemoteV1(root,{...process.env,SEMIO_TEST_FILE_OFFLOAD:"always"} as never);
if(remote===undefined)throw Error("offload disabled");
const end=Date.now()+budget*1000;let cursor=0,stop=false;
const lane=async()=>{
 for(;;){
  const file=todo[cursor++];if(file===undefined||Date.now()>end||stop)return;
  const t0=Date.now();let row:Record<string,unknown>;
  try{
   const o=await remote(file,Number(process.env.PROOF_FILE_MS??"300000"),{language:"en",notice:()=>{}});
   if(o.kind==="ran"){const r=o.result.files.find(x=>x.file===file)??o.result.files[0]!;row={file,kind:"ran",origin:o.origin,status:r.status,pass:r.pass,fail:r.fail,error:r.error,tail:(r.tail??"").slice(-4000),output:o.output.slice(-Number(process.env.PROOF_OUTPUT_CHARS??"60000")),seconds:o.seconds};}
   else if(o.kind==="local")row={file,kind:"local",reason:o.reason,detail:o.detail,attempted:o.attempted,seconds:(Date.now()-t0)/1000};
   else{row={file,kind:"cancelled"};stop=true;}
  }catch(e){row={file,kind:"error",detail:String((e as Error).message).slice(0,300),stack:String((e as Error).stack).slice(0,1500)};}
  appendFileSync(out,JSON.stringify(row)+"\n");
 }
};
await Promise.all(Array.from({length:parallel},lane));
console.log("remaining",todo.length-Math.min(cursor,todo.length));
process.exit(0);
