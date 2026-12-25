import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {basename,join,resolve} from "node:path";

/** 🛰️ Checks the workspaces of a stage with `repo cargo check` on fleet workers: the staged files travel as the digest-addressed delta on the worker's checkout (the overlay every remote operation takes, removed by the worker when the run ends or is cancelled), one workspace folder per run, one run per worker, side by side. `bun <this> <stage> <workspace-folder>[,<workspace-folder>…]`, from the repository root; a workspace folder is the repository path of a folder whose `Cargo.toml` declares `[workspace]`. Each run asks for the learned peak of its workspace (`STAGE_CARGO_MEGABYTES` overrides it). A worker that refuses (another base of a named file, busy, not ready) is passed over for the next one. A green verdict proves darwin-arm64 only. The hub only uploads; every outcome with its log tail lands in `~/.local/share/semio/stage-cargo-remote/<stage>/`.
 * @see ../../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts */
const [stageArgument,crateArgument]=process.argv.slice(2);
if(!stageArgument||!crateArgument)throw new Error("usage: <stage> <workspace-folder>[,<workspace-folder>…]");
const root=process.cwd(),stage=resolve(stageArgument),manifest=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")) as {bases:Record<string,string|null>;deletes:string[]},platform="darwin-arm64",excluded=new Set(["g1-m01"]),patienceMilliseconds=Number(process.env.STAGE_CARGO_PATIENCE_MINUTES??30)*60_000;
const offload=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload");
const {runRemoteOperationV1}=await import(join(process.env.STAGE_CARGO_CLIENT_ROOT??root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts")),{remoteRunArgumentsV1}=await import(join(offload,"🛰️remote-operation/⌨️command/🟦️.ts")),{remoteOperationTableV1}=await import(join(offload,"🛰️remote-operation/📐️policy/🟦️.ts")),{fleetCheckoutReplicaV1}=await import(join(offload,"🔬️checkout-test/🧭️replica/🟦️.ts"));
const entries:{path:string;op:"write"|"delete";base?:string;after?:string}[]=[],bytes=new Map<string,Uint8Array>();
for(const [path,base] of Object.entries(manifest.bases)){
 if(manifest.deletes.includes(path)){entries.push({path,op:"delete",...base?{base}:{}});continue;}
 const content=readFileSync(join(stage,"tree",path)),after=createHash("sha256").update(content).digest("hex");
 bytes.set(after,content);entries.push({path,op:"write",...base?{base}:{},after});
}
const out=join(homedir(),".local/share/semio/stage-cargo-remote",basename(stage)+(process.env.STAGE_CARGO_CLIENT_ROOT?"-staged-client":""));mkdirSync(out,{recursive:true});
const stop=new AbortController();for(const name of ["SIGINT","SIGTERM","SIGHUP"] as const)process.once(name,()=>stop.abort());
const busy=new Set<string>();
/** 🧠️ Free memory in MB of every worker as the fleet status reports it now; a worker it does not name counts as 0. */
const freeMemory=async():Promise<ReadonlyMap<string,number>>=>new Map((await new Response(Bun.spawn(["repo","fleet","status","--section=workers"],{cwd:root,stdout:"pipe",stderr:"ignore",signal:stop.signal}).stdout).text()).split("\n").flatMap(line=>{const found=/^\s+(\S+)\s.*?memory free (\d+) MB/u.exec(line);return found===null?[]:[[found[1]!,Number(found[2])] as const];}));
/** 🧍️ The ready worker with the most free memory that runs no crate of this call and was not tried in this round; both lists are read again every time. */
const take=async(tried:ReadonlySet<string>):Promise<string|undefined>=>{const [ready,free]=await Promise.all([fleetCheckoutReplicaV1(root)!.peers!(platform,stop.signal,undefined,"cargo"),freeMemory()]);const worker=[...ready].sort((left,right)=>(free.get(right)??0)-(free.get(left)??0)).find(origin=>!excluded.has(origin)&&!busy.has(origin)&&!tried.has(origin));if(worker!==undefined)busy.add(worker);return worker;};
const results=await Promise.all(crateArgument.split(",").map(async(folder,index)=>{
 const refused:string[]=[],tried=new Set<string>(),started=Date.now(),crate=folder.replace(/\/$/u,"");
 while(!stop.signal.aborted){
  const worker=await take(tried);
  if(worker===undefined){if(Date.now()-started>patienceMilliseconds)break;console.error(crate+": no worker free; next round in 60 s");await new Promise(done=>setTimeout(done,60_000));tried.clear();continue;}
  tried.add(worker);
  try{
   const parsed=remoteRunArgumentsV1(["run","--on="+worker,"--seconds=1800",...process.env.STAGE_CARGO_MEGABYTES?["--memory="+process.env.STAGE_CARGO_MEGABYTES]:[],"cargo","check",crate],remoteOperationTableV1(),root);
   const outcome=await runRemoteOperationV1({root,memoRoot:mkdtempSync(join(tmpdir(),"semio-stage-cargo-")),environment:{...process.env},id:parsed.id,arguments:parsed.arguments,target:parsed.target,budget:{seconds:1800,memoryMegabytes:parsed.memoryMegabytes??remoteOperationTableV1().get(parsed.id)!.spec.memoryMegabytes},language:"en",signal:stop.signal,overlay:{value:{entries},bytes},ports:{replica:fleetCheckoutReplicaV1(root)!},onProgress:(line:unknown)=>console.error(worker+" "+(typeof line==="string"?line:JSON.stringify(line)).slice(0,160))});
   writeFileSync(join(out,index+"-"+worker+".json"),JSON.stringify({crate,outcome},null,1));
   if(outcome.kind==="fault"){refused.push(worker+": "+outcome.fault.code+" "+String(outcome.fault.en).slice(0,300));console.error(refused.at(-1));if(outcome.fault.code==="refused-argument"||outcome.fault.code==="unknown-operation")break;continue;}
   const row=outcome.result as {exitCode?:number;tail?:string};
   return {crate,verdict:row.exitCode===0?"green":"red",platform,worker,seconds:Math.round((Date.now()-started)/1000),refused,detail:row.exitCode===0?"":String(row.tail??"").slice(-2500)};
  }finally{busy.delete(worker);}
 }
 return {crate,verdict:"not-checked",platform,worker:null,seconds:Math.round((Date.now()-started)/1000),refused,detail:""};
}));
writeFileSync(join(out,"result.json"),JSON.stringify({stage,at:new Date().toISOString(),platform,results},null,1));
for(const row of results)console.log(JSON.stringify(row));
process.exitCode=results.every(row=>row.verdict==="green")?0:1;
