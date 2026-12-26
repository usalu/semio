import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,readFileSync,writeFileSync} from "node:fs";
import {homedir,tmpdir} from "node:os";
import {join,resolve} from "node:path";

/** 🛰️ Runs one remote operation (`cargo check`, `cargo build`, `test-file`, `typecheck`) of the norm repair stage on a named fleet worker: `bun <this> <stage> <workers,comma> <label> -- <operation words>`, from the repository root. The staged files travel as the digest-addressed delta on the worker's checkout; a refusing worker is retried (round robin) for `STAGE_PATIENCE_MINUTES` (default 180). The hub only uploads; every outcome lands in `~/.local/share/semio/norm-repair-stage-runs/`. */
const [stageArgument,workerArgument,label,separator,...words]=process.argv.slice(2);
if(!stageArgument||!workerArgument||!label||separator!=="--"||!words.length)throw new Error("usage: <stage> <workers> <label> -- <operation words>");
const root=process.cwd(),stage=resolve(stageArgument),manifest=JSON.parse(readFileSync(join(stage,"stage.json"),"utf8")) as {bases:Record<string,string|null>;deletes:string[]};
const offload=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload");
const {runRemoteOperationV1}=await import(join(offload,"🛰️remote-operation/🔌️client/🟦️.ts")),{remoteRunArgumentsV1}=await import(join(offload,"🛰️remote-operation/⌨️command/🟦️.ts")),{remoteOperationTableV1}=await import(join(offload,"🛰️remote-operation/📐️policy/🟦️.ts")),{fleetCheckoutReplicaV1}=await import(join(offload,"🔬️checkout-test/🧭️replica/🟦️.ts"));
const entries:{path:string;op:"write"|"delete";base?:string;after?:string}[]=[],bytes=new Map<string,Uint8Array>();
for(const [path,base] of Object.entries(manifest.bases)){
 if(manifest.deletes.includes(path)){entries.push({path,op:"delete",...base?{base}:{}});continue;}
 const content=readFileSync(join(stage,"tree",path)),after=createHash("sha256").update(content).digest("hex");
 bytes.set(after,content);entries.push({path,op:"write",...base?{base}:{},after});
}
const out=join(homedir(),".local/share/semio/norm-repair-stage-runs");mkdirSync(out,{recursive:true});
const stop=new AbortController();for(const name of ["SIGINT","SIGTERM","SIGHUP"] as const)process.once(name,()=>stop.abort());
const workers=workerArgument.split(","),seconds=Number(process.env.STAGE_SECONDS??10800),memory=process.env.STAGE_MEGABYTES,started=Date.now(),patience=Number(process.env.STAGE_PATIENCE_MINUTES??180)*60_000,refused:string[]=[];
for(let turn=0;!stop.signal.aborted&&Date.now()-started<patience;turn++){
 const worker=workers[turn%workers.length]!;
 const parsed=remoteRunArgumentsV1(["run","--on="+worker,"--seconds="+seconds,...memory?["--memory="+memory]:[],...words],remoteOperationTableV1(),root);
 const outcome=await runRemoteOperationV1({root,memoRoot:mkdtempSync(join(tmpdir(),"semio-norm-repair-")),environment:{...process.env},id:parsed.id,arguments:parsed.arguments,target:parsed.target,budget:{seconds,memoryMegabytes:parsed.memoryMegabytes??remoteOperationTableV1().get(parsed.id)!.spec.memoryMegabytes},language:"en",signal:stop.signal,overlay:{value:{entries},bytes},ports:{replica:fleetCheckoutReplicaV1(root)!},onProgress:(line:unknown)=>console.log(worker+" "+(typeof line==="string"?line:JSON.stringify(line)).slice(0,400))});
 writeFileSync(join(out,label+"-"+turn+"-"+worker+".json"),JSON.stringify({words,entries:entries.length,at:new Date().toISOString(),outcome},null,1));
 if(outcome.kind==="fault"){refused.push(worker+": "+outcome.fault.code+" "+String(outcome.fault.en).slice(0,600));console.log(refused.at(-1));if(outcome.fault.code==="refused-argument"||outcome.fault.code==="unknown-operation")break;await new Promise(done=>setTimeout(done,60_000));continue;}
 const row=outcome.result as {exitCode?:number;tail?:string};
 console.log(JSON.stringify({worker,exitCode:row.exitCode,seconds:Math.round((Date.now()-started)/1000)}));console.log(String(row.tail??"").slice(-6000));
 process.exit(row.exitCode===0?0:1);
}
process.exit(2);
