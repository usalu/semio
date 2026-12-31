import {createHash} from "node:crypto";
import {lstatSync,readFileSync,writeFileSync} from "node:fs";
import {join,relative} from "node:path";

const [copy,checkout,stage,work]=process.argv.slice(2) as [string,string,string,string];
const module="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/",stageRun=module+"🚉️land/🎭️stage-run/";
const load=(path:string)=>import(join(copy,path));
const sum=(path:string):string=>createHash("sha256").update(readFileSync(path)).digest("hex");
const result:Record<string,unknown>={completed:false};
const abort=new AbortController();
for(const name of ["SIGINT","SIGTERM"] as const)process.on(name,()=>{console.log("[runner] "+name+": stopping");abort.abort();});

const run=await load(stageRun+"🟦️.ts"),clone=await load(stageRun+"🐑️clone/🟦️.ts"),pool=await load(stageRun+"🎰️pool/🟦️.ts"),log=await load(module+"🧺️tree-copy-log/🟦️.ts"),omitted=await load(module+"🫥️omitted/🟦️.ts");
const staged=Object.keys(JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")).bases);
const loaded=new Set(Object.keys(require.cache));
const proof=staged.map(path=>({path,loaded:loaded.has(join(copy,path)),same:sum(join(copy,path))===sum(join(stage,"tree",path))}));
const fromLive=[...loaded].filter(path=>path.startsWith(checkout+"/")&&staged.includes(relative(checkout,path)));
for(const row of proof)if(row.loaded||!row.same)console.log(`[stage] ${row.same?"the stage's text":"NOT the stage's text"} ${row.loaded?"loaded":"in the copy"} ${sum(join(copy,row.path)).slice(0,16)} ${row.path}`);
result.proof={files:proof.length,same:proof.filter(row=>row.same).length,loaded:proof.filter(row=>row.loaded).map(row=>row.path),modules:loaded.size,changedLoadedFromLive:fromLive};
result.omitted=omitted.OMITTED_FOLDERS_V1.omitted;
const save=():void=>writeFileSync(join(work,"out","runner.json"),JSON.stringify(result));
const must=["🐜️tree-copy/🟦️.ts","🐑️clone/🟦️.ts","🎭️stage-run/🟦️.ts","🔁️change-sync/🟦️.ts","🔄️refresh/🟦️.ts"];
if(proof.some(row=>!row.same)||fromLive.length||must.slice(0,4).some(end=>!proof.some(row=>row.loaded&&row.path.endsWith(end)))){result.error="the loaded code is not shown to be the stage's";save();console.error(result.error);process.exit(2);}

const calls:{source:string;target:string;laid:boolean;seconds:number}[]=[];
const trace=log.treeCopyTraceV1(join(work,"out","trace"));
let told=Date.now();
const ports={
 overlayBase:join(work,"p"),pool:{...pool.STAGE_POOL_POLICY_V1,count:1},journal:null,
 cloneTree:async(source:string,target:string,signal?:AbortSignal):Promise<boolean>=>{
  const began=performance.now();
  const laid=await clone.cloneTreeV1(source,target,signal,{trace,progress:(count:{entries:number})=>{if(Date.now()-told<10000)return;told=Date.now();console.log(`[copy] ${relative(checkout,source)}: ${count.entries} entries`);}});
  calls.push({source,target,laid,seconds:(performance.now()-began)/1000});
  return laid;
 }
};
const environment=Object.fromEntries(Object.entries(process.env).filter((row):row is [string,string]=>row[1]!==undefined));
const began=performance.now();
try{
 await run.withStageOverlayV1({root:checkout,directory:join(work,"stage"),files:[],language:"en",environment,notice:(line:string)=>console.log(line),signal:abort.signal},ports,async(overlay:string)=>{result.overlay=overlay;result.completed=true;});
}catch(error){result.error=String((error as Error).stack??error);console.error(result.error);}
result.seconds=(performance.now()-began)/1000;
result.stopped=abort.signal.aborted;
result.refused=calls.filter(call=>!call.laid&&lstatSync(call.target,{throwIfNoEntry:false})===undefined).map(call=>call.source);
result.calls={count:calls.length,laid:calls.filter(call=>call.laid).length,targets:calls.filter(call=>call.laid).map(call=>call.target),largest:[...calls].sort((left,right)=>right.seconds-left.seconds).slice(0,8).map(call=>({source:relative(checkout,call.source),seconds:Math.round(call.seconds*10)/10}))};
save();
process.exit(result.completed?0:1);
