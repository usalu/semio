import {appendFileSync,writeFileSync,readFileSync} from "node:fs";
const live="/Users/ueli/Documents/semio/",B=live+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const {offloadCheckoutTestV1,checkoutTestMemoRootV1}=await import(B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts");
const {landChangesetV1,readLandPolicyV1}=await import(B+"🚉️land/🟦️.ts");
const {fleetCheckoutReplicaV1}=await import(B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts");
const [listPath,out,...workers]=process.argv.slice(2) as string[];
const stage=process.env.HOME+"/.local/share/semio/crates-day-stage";
const item=JSON.parse(readFileSync(listPath!,"utf8")) as {label:string;paths:string[];need:number};
const changeset=landChangesetV1(stage,readLandPolicyV1());
const entries=changeset.entries.map((r:any)=>({path:r.path,op:r.op,...r.base?{base:r.base}:{},...r.after?{after:r.after}:{}})),bytes=new Map<string,Uint8Array>();
for(const r of changeset.entries)if(r.after&&changeset.bytes.has(r.path))bytes.set(r.after,changeset.bytes.get(r.path));
const environment={...process.env,SEMIO_WORKSPACE_ROOT:live.slice(0,-1)},platform=`${process.platform}-${process.arch}`;
const replica=fleetCheckoutReplicaV1(live.slice(0,-1))!;
const log=(row:object)=>appendFileSync(out!,JSON.stringify(row)+"\n");
let settled=false;
for(const worker of workers){
 const started=Date.now();let cut;for(let i=0;i<24&&!cut;i++){cut=await replica.cut();if(!cut)await Bun.sleep(5000);}
 const done=await offloadCheckoutTestV1({root:live.slice(0,-1),memoRoot:checkoutTestMemoRootV1(live.slice(0,-1)),environment,file:item.paths[0]!,target:{platform,...worker==="any"?{}:{worker}},needMegabytes:item.need,overlay:{value:{entries,gate:{kind:"cargo",paths:item.paths}},bytes},...cut?{cut}:{},budgetSeconds:2400,language:"en",retryMilliseconds:0,onStage:(s:string)=>process.stdout.write(`${worker} ${s}\n`)});
 const base={label:item.label,worker,seconds:Math.round((Date.now()-started)/1000),at:new Date().toISOString()};
 if(done.kind==="done"){log({...base,outcome:"done",origin:done.origin,exitCode:done.exitCode,result:done.result,stderr:done.stderr.slice(-4000)});process.stdout.write(`${worker} exit ${done.exitCode} ${JSON.stringify(done.result).slice(0,6000)}\n`);settled=true;break;}
 log({...base,outcome:done.kind,reason:done.kind==="local"?done.reason:"unmet",detail:done.detail.slice(-12000)});
 process.stdout.write(`${worker} ${done.kind==="local"?done.reason:"unmet"}: ${done.detail.slice(-800)}\n`);
}
if(!settled)process.stdout.write("NOT RUN\n");
process.exit(0);
