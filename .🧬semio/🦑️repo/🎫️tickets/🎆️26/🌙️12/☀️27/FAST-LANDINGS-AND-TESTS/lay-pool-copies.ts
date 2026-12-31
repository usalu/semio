import {existsSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {join,relative} from "node:path";

const [checkout,base,work,only]=process.argv.slice(2) as [string,string,string,string];
const module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",stageRun=module+"🚉️land/🎭️stage-run/",load=(path:string)=>import(join(checkout,path));
const run=await load(stageRun+"🟦️.ts"),clone=await load(stageRun+"🐑️clone/🟦️.ts"),pool=await load(stageRun+"🎰️pool/🟦️.ts"),log=await load(module+"🧺️tree-copy-log/🟦️.ts");
if(!readFileSync(join(checkout,stageRun+"🐑️clone/🟦️.ts"),"utf8").includes("tree-copy"))throw new Error("live does not copy in portions");
const abort=new AbortController(),trace=log.treeCopyTraceV1(join(work,"trace"));
for(const name of ["SIGINT","SIGTERM"] as const)process.on(name,()=>{console.log("[pool] "+name+": stopping");abort.abort();});
let told=Date.now();
/** ✋️ Asked at every rest of a copy: waits while somebody else is to have the lock for copies. */
const proceed=async():Promise<void>=>{
 if(!existsSync(join(work,"pause")))return;
 writeFileSync(join(work,"paused"),"");
 while(existsSync(join(work,"pause"))&&!abort.signal.aborted)await Bun.sleep(500);
 rmSync(join(work,"paused"),{force:true});
};
const cloneTree=(source:string,target:string,signal?:AbortSignal):Promise<boolean>=>clone.cloneTreeV1(source,target,signal,{trace,proceed,progress:(count:{entries:number})=>{if(Date.now()-told>30000){told=Date.now();console.log(`[copy] ${relative(checkout,source)}: ${count.entries} entries`);}}});
const environment=Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>row[1]!==undefined));
const lay=(count:number,body:()=>Promise<void>):Promise<void>=>{
 const began=performance.now();
 return run.withStageOverlayV1({root:checkout,directory:join(work,"stage"),files:[],language:"en",environment,notice:(line:string)=>console.log(line),signal:abort.signal},{overlayBase:base,pool:{...pool.STAGE_POOL_POLICY_V1,count},journal:null,cloneTree},async(overlay:string)=>{
  console.log(`[pool] ${overlay} stands after ${Math.round((performance.now()-began)/1000)} s`);await body();
 });
};
try{await lay(1,async()=>{if(only!=="0")await lay(2,async()=>{});});}catch(error){console.error("[pool] "+String((error as Error).stack??error).slice(0,1500));process.exit(1);}
