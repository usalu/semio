import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fleetSignedFetchV1,syncFleetIdentityV1} from "../../../🛰️fleet/🪪️identity/🟦️.ts";
import schema from "../../../🛰️fleet/🪪️identity/🧵️signature-pool/🧬️schema/🔣️.json" with {type:"json"};
import {startRemoteCacheServerV1,type RemoteCacheServerV1} from "../../🟦️.ts";

const hammer=schema.definitions.Hammer.const,scratch:string[]=[],servers:RemoteCacheServerV1[]=[];
const directory=(label:string)=>{const path=mkdtempSync(join(tmpdir(),`rcache-hammer-${label}-`));scratch.push(path);return path;};
afterAll(async()=>{for(const server of servers)await server.stop();for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const quantile=(values:number[],fraction:number)=>{const sorted=[...values].sort((left,right)=>left-right);return Math.round(sorted[Math.min(sorted.length-1,Math.floor(sorted.length*fraction))]??0);};
const thread=()=>{const usage=process.threadCpuUsage();return (usage.user+usage.system)/1000;};

async function round(workers:number,mix:string,seconds:number){
 const store=directory("group"),roots=Array.from({length:hammer.machines},(_,index)=>{
  const origin=`g1-m${String(index+1).padStart(2,"0")}`,root=directory(origin);mkdirSync(join(root,".cache","f"),{recursive:true});
  writeFileSync(join(root,".cache","f","machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins",origin),{recursive:true});return root;
 }),server=directory("g1-server");
 mkdirSync(join(server,".cache","f"),{recursive:true});writeFileSync(join(server,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins","g1-server"),{recursive:true});
 for(const root of[...roots,server])expect((await syncFleetIdentityV1({root})).error).toBeUndefined();
 let requests=0;
 const running=await startRemoteCacheServerV1({directory:directory("cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"semio",tokens:{},validation:"off",signatureWorkers:workers,fleet:{storeRoot:store,group:"g1",networks:["127.0.0.0/8"]},onEvent:event=>{if(event.stage==="request")requests++;}});
 servers.push(running);
 const rootsFile=join(directory("roots"),"roots.json");writeFileSync(rootsFile,JSON.stringify(roots));
 const started=thread(),children=Array.from({length:hammer.processes},(_,index)=>Bun.spawn(["bun",join(import.meta.dir,"client.ts"),String(running.port),rootsFile,String(hammer.concurrencyPerProcess),String(seconds),"abc"[index]!,mix],{stdout:"pipe",stderr:"pipe"}));
 const rows=await Promise.all(children.map(async child=>{const text=await new Response(child.stdout).text();await child.exited;return JSON.parse(text) as {bad:number;ms:number[];health:number[]};}));
 const used=thread()-started,all=rows.flatMap(row=>row.ms),health=rows.flatMap(row=>row.health);
 const status=await (await fleetSignedFetchV1({root:roots[0]!,audience:"cache"})(`http://127.0.0.1:${running.port}/status`)).json() as {fleet:{signatures?:{workers:number;batches:number;items:number;inline:number;largestBatch:number}}};
 await running.stop();
 return {workers,signatures:status.fleet.signatures,mix,requests,bad:rows.reduce((sum,row)=>sum+row.bad,0),answered:all.length,mainMicrosPerRequest:Math.round(used*1000/Math.max(1,requests)),p50:quantile(all,.5),p99:quantile(all,.99),max:quantile(all,1),healthP99:quantile(health,.99)};
}

/** 🧵️ Contract: the 300-way hammer of signed requests (3 processes of 100 requests in flight each, the shape of the fleet burst measured on the coordinator) is answered completely and correctly with the pool and without it, the event loop spends clearly less of its own CPU per request with the pool, and the numbers are printed so a run documents the tails.
 * @see ../../../🛰️fleet/🪪️identity/🧵️signature-pool/🧬️schema/🔣️.json */
test("300 signed requests in flight: every answer is right, and the pool takes the verification off the event loop",async()=>{
 const inline=await round(0,"miss",hammer.seconds),pooled=await round(3,"miss",hammer.seconds),real=await round(3,"real",hammer.seconds);
 console.log(JSON.stringify({inline,pooled,real}));
 for(const row of[inline,pooled,real]){expect(row.bad,JSON.stringify(row)).toBe(0);expect(row.answered).toBeGreaterThan(1000);}
 expect(inline.signatures?.workers,"inline: no worker").toBe(0);expect(pooled.signatures?.workers,"the status names the workers").toBe(3);
 expect(pooled.signatures!.items,"nearly every signature was checked by a worker").toBeGreaterThan(pooled.requests*0.9);expect(pooled.signatures!.largestBatch).toBeGreaterThan(1);
 expect(pooled.mainMicrosPerRequest,"event loop CPU per request, pool against inline").toBeLessThan(inline.mainMicrosPerRequest*hammer.maximumMainThreadShareOfInline);
},{timeout:120000});
