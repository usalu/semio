import {Database} from "bun:sqlite";
import {mkdirSync,mkdtempSync,readFileSync,rmdirSync,rmSync} from "node:fs";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const base=pathToFileURL(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations")+"/");
const {GENERATION_POLICY_V1,createNodeFilePortV1}=await import(new URL("🟨️.mjs",base).href);
const {createFileClaimLeasePortV1}=await import(new URL("🧩️claims/🟨️.mjs",base).href);
const {createSliceCustodyV1}=await import(new URL("🔐️custody/🟨️.mjs",base).href);
const {createMockHost,ringFiles,seed}=await import(new URL("🧪️tests/🏃️world/🟦️.ts",base).href);
const {loadGenerationGraphV1}=await import(new URL("🔌️load/🟨️.mjs",base).href);
const generated=join(import.meta.dir,"🗑️generated"),keys=["p1","p4"],count=12,missing="d".repeat(64),token="env:SEMIO_SOURCE_CLOSURE_"+missing;
using model=new Database(":memory:");
const targeted=process.argv.includes("--targeted"),requested=keys.length,expected=model.query("SELECT count(value) AS owners FROM json_each(?)").get(JSON.stringify(keys)) as {owners:number};
const variants=["local without claim","local with claim","restored with claim"];
mkdirSync(generated,{recursive:true});
let differences=0;
try{
 for(const variant of variants){
  const workspace=mkdtempSync(join(generated,"cr-")),root=join(workspace,".gen"),pointerPath=join(root,GENERATION_POLICY_V1.pointer);
  const pointer=()=>JSON.parse(readFileSync(pointerPath,"utf8"));
  try{
   const mock=createMockHost(workspace),original=mock.host.discoverPart,expand=mock.host.expand;
   await seed(workspace,ringFiles(count));
   let derived=false,settlements=0;
   mock.host.discoverPart=async(...args:Parameters<typeof original>)=>{
    const part=await original(...args);
    return{...part,owners:part.owners.map((row:{name:string;node?:object})=>keys.includes(row.name)&&row.node?{...row,node:{...row.node,fixtureClosure:derived?"regenerated":token}}:row)};
   };
   await loadGenerationGraphV1(mock.host);
   const observed=pointer(),host={...mock.host,
    async expand(projects:Record<string,unknown>){
     if(JSON.stringify(projects).includes(token))throw Object.assign(Error("closure-missing:"+missing),{code:"closure-missing",missingClosure:missing,missingNamespace:"build-input-closures",missingProjects:keys});
     return expand(projects);
    },
    async settleClosure(){settlements++;derived=true;return"re-derived";},
    async verifyClosure({namespace,key}:{namespace:string;key:string}){
     return namespace==="build-input-closures"&&key===missing?false:undefined;
    },
   };
   mock.log.length=0;
   if(variant.endsWith("with claim")){
    const custody=createSliceCustodyV1({root,fs:createNodeFilePortV1(),lease:createFileClaimLeasePortV1(join(workspace,"claim-leases"))});
    host.withBuilder=async(body:Function,request?:{dirty:string[];structural:boolean})=>{
     const claim=await custody.hold({owners:request?.dirty,structural:request?.structural??true});
     try{return await body({root},{published:mock.published},claim);}finally{await claim.release();}
    };
   }
   if(variant.startsWith("restored")){
    let once=true;
    Object.assign(host,{exchange:{upload:false,ahead:async()=>once,restore:async()=>{
     if(!once)return{status:"current"};
     once=false;
     return{status:"restored",generation:observed.generation,localManifest:observed.manifest,closures:{named:1,sent:0,fetched:0,missing:[{key:missing,namespace:"build-input-closures",projects:keys}]}};
    }}});
   }
   const outcome=await loadGenerationGraphV1(host).then(result=>({status:"served",owners:result.stats.ownersReinferred}),error=>({status:error.code??error.message,owners:0}));
   const full=mock.log.flatMap((row:{full:string[]})=>row.full),after=pointer();
   if(outcome.status!=="served"||settlements!==1||(targeted&&(outcome.owners!==expected.owners||JSON.stringify(full)!==JSON.stringify(keys))))differences++;
   console.log("[DEBUG] "+JSON.stringify({variant,requested,total:count,expected:expected.owners,outcome,settlements,full,cold:mock.log.some((row:{cold:boolean})=>row.cold),before:observed.generation,after:after.generation,stillObserved:after.manifest===observed.manifest}));
  }finally{rmSync(workspace,{recursive:true,force:true});}
 }
}finally{try{rmdirSync(generated);}catch{}}
process.exitCode=differences===0?0:1;
