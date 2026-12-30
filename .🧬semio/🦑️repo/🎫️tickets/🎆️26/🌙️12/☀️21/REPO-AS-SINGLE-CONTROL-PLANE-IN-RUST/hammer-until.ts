/** 🔨️ Repeats the real-mix round of the signature hammer until one answer is wrong, one request that must be refused is accepted, or both wanted counts are through: bun hammer-until.ts [requests] [refusals]. */
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fleetSignedFetchV1,rotateFleetIdentityV1,syncFleetIdentityV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import schema from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🧵️signature-pool/🧬️schema/🔣️.json" with {type:"json"};
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";

const expect=(value:unknown,message?:string)=>({toBeUndefined:():void=>{if(value!==undefined)throw new Error(message??String(value));}});
const hammer=schema.definitions.Hammer.const,scratch:string[]=[],servers:RemoteCacheServerV1[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-hammer-${label}-`));scratch.push(path);return path;};
const quantile=(values:number[],fraction:number)=>{const sorted=[...values].sort((left,right)=>left-right);return Math.round(sorted[Math.min(sorted.length-1,Math.floor(sorted.length*fraction))]??0);};
const thread=()=>{const usage=process.threadCpuUsage();return (usage.user+usage.system)/1000;};

let stage="";const at=(name:string):void=>{stage=name;console.error(new Date().toISOString()+" "+name);};
setInterval(()=>console.error(new Date().toISOString()+" still in: "+stage),60000).unref();
const kill=process.kill.bind(process);process.kill=((pid:number,signal?:string|number)=>{if(signal!==0)at(`kill ${pid} ${signal??"SIGTERM"} by ${new Error().stack?.split("\n").slice(2,5).join(" | ")}`);return kill(pid,signal as never);}) as typeof process.kill;
for(const signal of ["SIGTERM","SIGHUP","SIGINT"] as const)process.once(signal,()=>{at(`received ${signal} in ${stage}, parent ${process.ppid}`);for(const path of scratch)rmSync(path,{recursive:true,force:true});process.exit(signal==="SIGTERM"?143:129);});
async function round(workers:number,mix:string,seconds:number){
 const store=directory("group"),roots=Array.from({length:hammer.machines},(_,index)=>{
  const origin=`g1-m${String(index+1).padStart(2,"0")}`,root=directory(origin);mkdirSync(join(root,".cache","f"),{recursive:true});
  writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins",origin),{recursive:true});return root;
 }),server=directory("g1-server");
 mkdirSync(join(server,".cache","f"),{recursive:true});writeFileSync(join(server,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins","g1-server"),{recursive:true});
 for(const root of[...roots,server])expect((await syncFleetIdentityV1({root})).error).toBeUndefined();
 at("enrol");
 const enrol=async(origin:string,group:string,into:string)=>{const root=directory(origin);mkdirSync(join(root,".cache","f"),{recursive:true});mkdirSync(join(into,"v1","origins",origin),{recursive:true});writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:group,storeRoot:into,key:"k"}));expect((await syncFleetIdentityV1({root})).error).toBeUndefined();return root;};
 const rotated=await enrol("g1-rot","g1",store),retired=await enrol("g1-ret","g1",store),foreign=await enrol("g2-m01","g2",directory("foreign-group"));
 let requests=0;
 const running=await startRemoteCacheServerV1({directory:directory("cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"semio",tokens:{},validation:"off",signatureWorkers:workers,fleet:{storeRoot:store,group:"g1",networks:["127.0.0.0/8"],registryTtlMilliseconds:200},onEvent:event=>{if(event.stage==="request")requests++;}});
 servers.push(running);
 at("serving");
 const rootsFile=join(directory("roots"),"roots.json");writeFileSync(rootsFile,JSON.stringify(roots));
 const changedFile=join(dirname(rootsFile),"changed.json");writeFileSync(join(dirname(rootsFile),"refusals.json"),JSON.stringify({rotated,retired,foreign,changedFile,settleMilliseconds:2000}));
 const started=thread(),children=Array.from({length:hammer.processes},(_,index)=>Bun.spawn(["bun",join("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🧵️signature-hammer","client.ts"),String(running.port),rootsFile,String(hammer.concurrencyPerProcess),String(seconds),"abc"[index]!,mix],{stdout:"pipe",stderr:"pipe"}));
 const change=mix!=="real"?undefined:new Promise<void>(done=>setTimeout(done,seconds*1000/3)).then(async()=>{
  writeFileSync(changedFile,"{}");
  await rotateFleetIdentityV1({root:rotated,originId:"g1-rot",group:"g1",roles:["cache-read","cache-write"]});expect((await syncFleetIdentityV1({root:rotated})).error).toBeUndefined();
  writeFileSync(join(store,"v1","origins","g1-ret","retired.json"),JSON.stringify({retired:true,wallMs:Date.now()}));
  writeFileSync(changedFile,JSON.stringify({atMs:Date.now()}));
 });
 const rows=await Promise.all(children.map(async child=>{const text=await new Response(child.stdout).text();await child.exited;return JSON.parse(text) as {bad:number;kinds:Record<string,number>;failures:Record<string,unknown>[];ms:number[];health:number[];answers:Record<string,Record<string,number>>;accepted:Record<string,unknown>[];acceptedCount:number;refusedWritesChecked:number;refusedWritesStored:number};}));
 at("clients done");
 await change;
 at("status");
 const refusals:Record<string,Record<string,number>>={};for(const row of rows)for(const [kind,statuses] of Object.entries(row.answers))for(const [status,count] of Object.entries(statuses)){const into=refusals[kind]??={};into[status]=(into[status]??0)+count;}
 const used=thread()-started,all=rows.flatMap(row=>row.ms),health=rows.flatMap(row=>row.health);
 const status=await (await fleetSignedFetchV1({root:roots[0]!,audience:"cache"})(`http://127.0.0.1:${running.port}/status`)).json() as {fleet:{signatures?:{workers:number;batches:number;items:number;inline:number;largestBatch:number}}};
 at("stop");
 await running.stop();
 at("stopped");
 return {workers,signatures:status.fleet.signatures,mix,requests,bad:rows.reduce((sum,row)=>sum+row.bad,0),failures:rows.flatMap(row=>row.failures).slice(0,5),broken:rows.reduce((sum,row)=>sum+(row.kinds.connection??0),0),refusals,accepted:rows.flatMap(row=>row.accepted).slice(0,5),acceptedCount:rows.reduce((sum,row)=>sum+row.acceptedCount,0),refusedWritesChecked:rows.reduce((sum,row)=>sum+row.refusedWritesChecked,0),refusedWritesStored:rows.reduce((sum,row)=>sum+row.refusedWritesStored,0),answered:all.length,mainMicrosPerRequest:Math.round(used*1000/Math.max(1,requests)),p50:quantile(all,.5),p99:quantile(all,.99),max:quantile(all,1),healthP99:quantile(health,.99)};
}

const wanted=Number(process.argv[2]??200000),wantedRefusals=Number(process.argv[3]??20000);let total=0,refused=0;const sum:Record<string,Record<string,number>>={};
try{
 for(let pass=1;total<wanted||refused<wantedRefusals;pass++){
  const row=await round(3,"real",hammer.seconds);total+=row.answered;
  for(const [kind,statuses] of Object.entries(row.refusals))for(const [status,count] of Object.entries(statuses)){const into=sum[kind]??={};into[status]=(into[status]??0)+count;if(!kind.includes(" "))refused+=count;}
  console.log(JSON.stringify({pass,total,answered:row.answered,refused,bad:row.bad,broken:row.broken,accepted:row.acceptedCount,refusedWritesStored:row.refusedWritesStored,p99:row.p99,failures:row.failures,acceptedRows:row.accepted}));
  for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});servers.length=0;
  if(row.bad>row.broken||row.acceptedCount>0||row.refusedWritesStored>0)break;
 }
}finally{for(const server of servers)await server.stop();for(const path of scratch)rmSync(path,{recursive:true,force:true});}
console.log(JSON.stringify({total,refused,statusByKind:sum}));
process.exit(0);
