import {appendFileSync,writeFileSync,existsSync,readFileSync} from "node:fs";
const live="/Users/ueli/Documents/semio/",B=live+"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const {offloadCheckoutTestV1,checkoutTestMemoRootV1}=await import(B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts");
const {landChangesetV1,readLandPolicyV1}=await import(B+"🚉️land/🟦️.ts");
const table=await import(live+"🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts");
const stage=process.env.HOME+"/.local/share/semio/common-batch-5a-stage";
const [mode,listPath,out,...workers]=process.argv.slice(2) as string[];
const items=JSON.parse(readFileSync(listPath!,"utf8")) as {kind:"tests"|"typecheck"|"cargo";paths:string[];label:string;need?:number}[];
const limits=readLandPolicyV1(),changeset=landChangesetV1(stage,limits);
const entries=changeset.entries.map((r:any)=>({path:r.path,op:r.op,...r.base?{base:r.base}:{},...r.after?{after:r.after}:{}})),bytes=new Map<string,Uint8Array>();
for(const r of changeset.entries)if(r.after&&changeset.bytes.has(r.path))bytes.set(r.after,changeset.bytes.get(r.path));
for(const path of (existsSync("extra.json")&&process.env.EXTRA?JSON.parse(readFileSync("extra.json","utf8")):[]) as string[]){const data=new Uint8Array(readFileSync(live+path)),after=new Bun.CryptoHasher("sha256").update(data).digest("hex");entries.push({path,op:"write",after});bytes.set(after,data);}
if(process.env.BASE){entries.length=0;bytes.clear();const path=JSON.parse(readFileSync(listPath!,"utf8"))[0].paths[0],data=new Uint8Array(readFileSync(live+path)),after=new Bun.CryptoHasher("sha256").update(data).digest("hex");entries.push({path,op:"write",base:after,after});bytes.set(after,data);for(const extra of (process.env.EXTRA?JSON.parse(readFileSync("extra.json","utf8")):[]) as string[]){const d=new Uint8Array(readFileSync(live+extra)),h=new Bun.CryptoHasher("sha256").update(d).digest("hex");entries.push({path:extra,op:"write",after:h});bytes.set(h,d);}}
const environment={...process.env,SEMIO_WORKSPACE_ROOT:live.slice(0,-1)};
const platform=`${process.platform}-${process.arch}`;
const log=(row:object)=>{appendFileSync(out!,JSON.stringify(row)+"\n");};
const {fleetCheckoutReplicaV1}=await import(B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🟦️.ts");
const replica=fleetCheckoutReplicaV1(live.slice(0,-1))!;
const takeCut=async()=>{for(let i=0;i<60;i++){const c=await replica.cut();if(c)return c;await Bun.sleep(5000);}return undefined;};
const queue=[...items];
const lanes=Number(process.env.LANES??2);
await Promise.all(Array.from({length:lanes},async()=>{
 for(let item=queue.shift();item;item=queue.shift()){
  let settled=false;
  for(let round=0;round<3&&!settled;round++)for(const worker of workers){
   let run="";const started=Date.now();const cut=existsSync("cut.json")&&process.env.FIXED_CUT?JSON.parse(readFileSync("cut.json","utf8")):await takeCut();
   const need=item.kind==="tests"?table.testFileNeedMegabytesV1(table.readTestFileBudgetsV1(),item.paths):item.need;
   const {executeOffloadV1}=await import(B+"🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts");
   const done=await offloadCheckoutTestV1({root:live.slice(0,-1),memoRoot:checkoutTestMemoRootV1(live.slice(0,-1)),environment,file:item.paths[0]!,target:{platform,worker},...need?{needMegabytes:need}:{},overlay:{value:{entries,gate:{kind:item.kind,paths:item.paths}},bytes},...cut?{cut}:{},budgetSeconds:item.kind==="tests"?900:item.kind==="cargo"?2400:1800,language:"en",...round>=1?{queue:true,queueMilliseconds:240000}:{},retryMilliseconds:0,onStage:(s:string)=>process.stdout.write(`${item.label}: ${worker} ${s}\n`),ports:{read:async(...a:any[])=>{const {readOffloadOutputsV1}=await import(B+"🌐️remote-execution/🚀️offload/🔌️client/🟦️.ts");const o=await (readOffloadOutputsV1 as any)(...a);writeFileSync(`out-${run}.txt`,o.stderr.toString("utf8")+"\n=== STDOUT ===\n"+o.stdout.toString("utf8"));return o;},execute:(input:any)=>{run=input.action.hash.slice(0,16);return executeOffloadV1(input);}}});
   const base={label:item.label,kind:item.kind,paths:item.kind==="typecheck"?item.paths.length:item.paths,worker,run,round,seconds:Math.round((Date.now()-started)/1000),at:new Date().toISOString()};
   if(done.kind==="done"){log({...base,outcome:"done",origin:done.origin,exitCode:done.exitCode,result:done.result,stderr:done.stderr.slice(-6000)});settled=true;process.stdout.write(`${item.label}: ${worker} exit ${done.exitCode} (${base.seconds}s)\n`);break;}
   log({...base,outcome:done.kind,reason:done.kind==="local"?done.reason:"unmet",detail:done.detail.slice(-12000)});
   process.stdout.write(`${item.label}: ${worker} ${done.kind==="local"?done.reason:"unmet"}: ${done.detail.slice(0,200)}\n`);
  }
  if(!settled)process.stdout.write(`${item.label}: NOT RUN\n`);
 }
}));
process.exit(0);
