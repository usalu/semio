import {mkdirSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {createHash} from "node:crypto";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";

const build="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build";
const ticket=import.meta.dir,generated=join(ticket,"🗑️generated"),workspace=process.cwd();
const immutable=resolve(workspace,".cache/s/08036a712e99"),physical=join(immutable,build);
const receiptPath=join(immutable,".snapshot.json");
const digest=(bytes:Buffer|string)=>createHash("sha256").update(bytes).digest("hex");
const receiptBytes=readFileSync(receiptPath),receipt=JSON.parse(receiptBytes.toString());
if(digest(readFileSync(join(immutable,".snapshot.rows")))!==receipt.digest)throw Error("Held source receipt differs");
const [baseline,candidate]=process.argv.slice(2);
const prior=process.env.SEMIO_SCOPED_BASELINE_ROOT??immutable;
const alternation=candidate?[false,true,true,false,false,true]:[false];
const {storeGateV1}=await import(pathToFileURL(join(workspace,"🧰️framework/🔨️modules/📁️filesystem/🔌️store-gate/🟦️.ts")).href);
const results=[];
for(const fused of alternation){
 const owner=join(fused?workspace:prior,build);
 const actor=fused?candidate:baseline;
 process.env.SEMIO_TOOL_SOURCE_SNAPSHOT=actor!;
 process.env.SEMIO_REPO_PROFILE="1";
 const config=JSON.parse(readFileSync(join(owner,"📸️snapshot/🔣️.json"),"utf8"));
 const limits={...config,roots:["📸️snapshot","🌐️remote-execution","🔧️tools","🕸️graph"],rustRoots:[],rootInputs:[]};
 const {snapshotAcquireV1}=await import(pathToFileURL(join(owner,"📸️snapshot/⏩️advance/🟦️.ts")).href);
 const {repoProfileV1}=await import(pathToFileURL(join(owner,"⏱️profile/🟨️.mjs")).href);
 const scratch=mkdtempSync(join(generated,"fc-")),store=join(scratch,"store"),base=join(scratch,"base");
 try{
  mkdirSync(store);await storeGateV1.settle(store);
  const profiler=repoProfileV1(),priorCount=profiler.summary().rows.length;
  const start=performance.now();
  const outcome=await snapshotAcquireV1({root:physical,lane:"probe",mode:"root",base,build:true},
   {store,base,heavyMembers:[],link:async()=>{}},limits);
  const elapsed=performance.now()-start;
  if(!outcome?.consistent||outcome.files!==outcome.copied)throw Error("Fresh capture required");
  const phases=profiler.summary().rows.slice(priorCount);
  if(!results.some(row=>row.fused===fused)){
   const python=process.env.SEMIO_TOOL_PYTHON;
   if(!python)throw Error("Managed Python oracle required");
   const oracle=Bun.spawnSync([python,"-I",join(ticket,"verify-fused-capture-oracle.py"),physical,outcome.snapshotRoot,
    outcome.snapshotRoot+"."+limits.storage.manifestFile,join(owner,"📸️snapshot/🧮️digest/🧬️schema/🔣️.json"),outcome.digest]);
   if(oracle.exitCode!==0)throw Error(oracle.stderr.toString());
   console.log(JSON.stringify({fused,oracle:JSON.parse(oracle.stdout.toString())}));
  }
  const sample={fused,actor,files:outcome.files,digest:outcome.digest,milliseconds:elapsed,phases};
  results.push(sample);
  console.log(JSON.stringify({...sample,phases:phases.filter((row:{phase?:string;name?:string})=>{
   const name=row.phase??row.name??"";
   return name.startsWith("snapshot.capture.")||name==="snapshot.lane.clone";
  })}));
 }finally{rmSync(scratch,{recursive:true,force:true});}
}
if(results.some(row=>row.digest!==results[0]!.digest||row.files!==results[0]!.files))throw Error("Fresh capture manifest digest differs");
if(digest(readFileSync(receiptPath))!==digest(receiptBytes))throw Error("Held source identity changed");
console.log(JSON.stringify({verifiedFreshSnapshots:results.length,subject:receipt.digest}));
