import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {syncFleetIdentityV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {startRemoteCacheServerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {createCasStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
const jsc=await import("bun:jsc") as {heapSize():number;heapStats():{objectCount:number;extraMemorySize:number;objectTypeCounts:Record<string,number>}};
const mix=process.argv[2]??"real",seconds=Number(process.argv[3]??30),host=process.argv[4]==="host";
const base=mkdtempSync(join(tmpdir(),"rcache-signed-")),dir=(l:string)=>{const p=join(base,l);mkdirSync(p,{recursive:true});return p;};
const store=dir("store"),roots=Array.from({length:4},(_,i)=>{const o=`g1-m0${i+1}`,r=dir(o);mkdirSync(join(r,".cache","f"),{recursive:true});writeFileSync(join(r,".cache","f","machine.json"),JSON.stringify({version:1,originId:o,groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins",o),{recursive:true});return r;});
const server=dir("server");mkdirSync(join(server,".cache","f"),{recursive:true});writeFileSync(join(server,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins","g1-server"),{recursive:true});
for(const root of[...roots,server])await syncFleetIdentityV1({root});
const report=(label:string)=>{Bun.gc(true);const s=jsc.heapStats(),t=s.objectTypeCounts;console.log(label.padEnd(10),"heap",(jsc.heapSize()/1048576).toFixed(0)+"MB","extra",(s.extraMemorySize/1048576).toFixed(0)+"MB","str",t.string,"promise",t.Promise,"asyncgen",t.AsyncFunctionGenerator,"lexenv",t.JSLexicalEnvironment,"fn",t.Function,"err",t.Error,"rss",(process.memoryUsage.rss()/1048576).toFixed(0)+"MB");};
const running=await startRemoteCacheServerV1({directory:dir("cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"semio",tokens:{},validation:"complete",signatureWorkers:3,...host?{hostStore:createCasStoreV1({root:dir("cas"),refuseOverCap:true})}:{},fleet:{storeRoot:store,group:"g1",networks:["127.0.0.0/8"]}});
const rootsFile=join(dir("roots"),"roots.json");writeFileSync(rootsFile,JSON.stringify(roots));
report("baseline");
const client="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🧵️signature-hammer/client.ts";
for(let round=1;round<=3;round++){
 const children=Array.from({length:3},(_,i)=>Bun.spawn([process.execPath,client,String(running.port),rootsFile,"100",String(seconds),"abc"[i]!,mix],{stdout:"pipe",stderr:"pipe"}));
 const rows=await Promise.all(children.map(async c=>{const t=await new Response(c.stdout).text();await c.exited;return JSON.parse(t) as {bad:number;ms:number[]};}));
 await Bun.sleep(500);report("round "+round);console.log("  answered",rows.reduce((s,r)=>s+r.ms.length,0),"bad",rows.reduce((s,r)=>s+r.bad,0));
}
await running.stop();rmSync(base,{recursive:true,force:true});
