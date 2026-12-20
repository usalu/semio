import {createHash,randomBytes} from "node:crypto";
import {actionResultOfV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/💾️store/🧪️tests/🧰️entries.ts";
import {fleetSignedFetchV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {readRemoteCachePolicyV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🟦️.ts";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {syncFleetIdentityV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";
import {startRemoteCacheServerV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🟦️.ts";
import {createCasStoreV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🗃️store/🟦️.ts";
const jsc=await import("bun:jsc") as {heapSize():number;heapStats():{objectCount:number;extraMemorySize:number;objectTypeCounts:Record<string,number>}};
const seconds=Number(process.argv[2]??45),rounds=Number(process.argv[3]??3),mode=process.argv[4]??"all",withAc=mode==="ac"||mode==="claim"||mode==="all",withClaim=mode==="claim"||mode==="all",withMiss=mode==="all"||mode==="ac",withHammer=mode!=="own";
const base=mkdtempSync(join(tmpdir(),"rcache-replay-")),dir=(l:string)=>{const p=join(base,l);mkdirSync(p,{recursive:true});return p;};
const store=dir("store"),roots=Array.from({length:4},(_,i)=>{const o=`g1-m0${i+1}`,r=dir(o);mkdirSync(join(r,".cache","f"),{recursive:true});writeFileSync(join(r,".cache","f","machine.json"),JSON.stringify({version:1,originId:o,groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins",o),{recursive:true});return r;});
const server=dir("server");mkdirSync(join(server,".cache","f"),{recursive:true});writeFileSync(join(server,".cache","f","machine.json"),JSON.stringify({version:1,originId:"g1-server",groupId:"g1",storeRoot:store,key:"k"}));mkdirSync(join(store,"v1","origins","g1-server"),{recursive:true});
for(const root of[...roots,server])await syncFleetIdentityV1({root});
const report=(label:string)=>{Bun.gc(true);const s=jsc.heapStats(),t=s.objectTypeCounts;console.log(label.padEnd(10),"heap",(jsc.heapSize()/1048576).toFixed(0)+"MB","extra",(s.extraMemorySize/1048576).toFixed(0)+"MB","str",t.string,"promise",t.Promise,"asyncgen",t.AsyncFunctionGenerator,"lexenv",t.JSLexicalEnvironment,"fn",t.Function,"err",t.Error,"rss",(process.memoryUsage.rss()/1048576).toFixed(0)+"MB");};
const all=readRemoteCachePolicyV1().server,workspace=dir("workspace");writeFileSync(join(workspace,"Cargo.toml"),"[package]\nname=\"x\"\n");
const sample=(label:string,collect:boolean)=>{if(collect)Bun.gc(true);const s=jsc.heapStats(),t=s.objectTypeCounts;console.log(label.padEnd(16),collect?"post-gc":"pre-gc ","heap",(jsc.heapSize()/1048576).toFixed(0)+"MB","extra",(s.extraMemorySize/1048576).toFixed(0)+"MB","objects",s.objectCount,"str",t.string,"promise",t.Promise,"asyncgen",t.AsyncFunctionGenerator,"lexenv",t.JSLexicalEnvironment,"fn",t.Function,"obj",t.Object,"err",t.Error,"rss",(process.memoryUsage.rss()/1048576).toFixed(0)+"MB");};
const casPolicy={...(await import("/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🧬️schema/🟦️.ts")).CAS_POLICY_V1,capBytes:96*1048576,minimumCapBytes:1,minAgeMs:1000};
const running=await startRemoteCacheServerV1({directory:dir("cache"),host:"127.0.0.1",port:0,maximumBytes:2**30,maximumEntryBytes:2**24,maximumAgeDays:30,defaultInstance:"semio",tokens:{},validation:"complete",signatureWorkers:3,maintenanceSeconds:3,blobSharePercent:50,blobRoom:all.blobRoom,retention:{minimumAgeMilliseconds:5000,targetHours:48,consistencyBatch:100,dropLogBytes:1048576},graph:all.graph,staleness:{mode:"dry-run",workspace,tree:undefined as never,recheckSeconds:5,manifestNames:all.staleness.manifestNames,examples:3} as never,hostStore:createCasStoreV1({root:dir("cas"),policy:casPolicy,refuseOverCap:true}),fleet:{storeRoot:store,group:"g1",root:server,networks:["127.0.0.0/8"]}} as never);
const rootsFile=join(dir("roots"),"roots.json");writeFileSync(rootsFile,JSON.stringify(roots));
sample("baseline",true);
const client="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🧵️signature-hammer/client.ts";
const url=`http://127.0.0.1:${running.port}/semio`,fetchers=roots.map(root=>fleetSignedFetchV1({root,audience:"cache"}));
const tally:Record<string,number>={};const count=(label:string,status:number)=>{const key=label+":"+status;tally[key]=(tally[key]??0)+1;};
const own=async(end:number)=>{let sequence=0;await Promise.all(Array.from({length:24},async(_,lane)=>{const f=fetchers[lane%fetchers.length]!;while(Date.now()<end){
 const blobs=Array.from({length:1+Math.floor(Math.random()*4)},()=>randomBytes(1024*(1+Math.floor(Math.random()*64)))),hashes=blobs.map(blob=>createHash("sha256").update(blob).digest("hex"));
 for(const [index,blob] of blobs.entries()){const r=await f(`${url}/cas/${hashes[index]}`,{method:"PUT",body:blob});await r.arrayBuffer();count("cas-put",r.status);}
 if(!withAc){for(const hash of hashes){const r=await f(`${url}/cas/${hash}`);await r.arrayBuffer();count("cas-get",r.status);}continue;}
 const result=actionResultOfV1(blobs),key=createHash("sha256").update(result).update(String(sequence++)+lane).digest("hex"),owner="o"+lane;
 let r:Response={status:0,arrayBuffer:async()=>new ArrayBuffer(0)} as never;if(withClaim){r=await f(`${url}/claim/ac/${key}`,{method:"POST",body:JSON.stringify({owner,ttlMilliseconds:20000})});await r.arrayBuffer();count("claim",r.status);}
 r=await f(`${url}/ac/${key}`,{method:"PUT",body:result});await r.arrayBuffer();count("ac-put",r.status);
 if(withClaim){r=await f(`${url}/claim/ac/${key}/renew`,{method:"POST",body:JSON.stringify({owner,ttlMilliseconds:20000})});await r.arrayBuffer();count("renew",r.status);}
 r=await f(`${url}/ac/${key}`);await r.arrayBuffer();count("ac-get",r.status);
if(withClaim){r=await f(`${url}/claim/ac/${key}/await?timeoutMilliseconds=50`);await r.arrayBuffer();count("await",r.status);}
 if(withClaim){r=await f(`${url}/claim/ac/${key}/release`,{method:"POST",body:JSON.stringify({owner,ttlMilliseconds:1})});await r.arrayBuffer();count("release",r.status);}
 r=await f(`${url}/ac/${"f".repeat(63)}${(sequence%16).toString(16)}`);await r.arrayBuffer();count("ac-miss",r.status);
}}));};
for(let round=1;round<=rounds;round++){
 const end=Date.now()+seconds*1000,children=Array.from({length:withHammer?3:0},(_,i)=>Bun.spawn([process.execPath,client,String(running.port),rootsFile,"60",String(seconds),"abc"[i]!,"real"],{stdout:"pipe",stderr:"pipe"}));
 await Promise.all([mode==="hammer"?Promise.resolve():own(end),...children.map(async c=>{await new Response(c.stdout).text();await c.exited;})]);
 sample("round "+round,false);sample("round "+round,true);console.log("  usage",JSON.stringify({entries:running.store.usage().entries,bytes:running.store.usage().bytes,pins:running.store.usage().pins?.objects}),"tally",JSON.stringify(tally));
}
if(process.env.SNAP!==undefined){Bun.gc(true);const raw=Bun.generateHeapSnapshot("v8") as unknown;if(process.env.SNAPFILE!==undefined)writeFileSync(process.env.SNAPFILE,typeof raw==="string"?raw:JSON.stringify(raw));const snapshot=(typeof raw==="string"?JSON.parse(raw):raw) as {snapshot:{meta:{node_fields:string[];node_types:string[][]}};nodes:number[];strings:string[]};
 const fields=snapshot.snapshot.meta.node_fields,width=fields.length,typeAt=fields.indexOf("type"),nameAt=fields.indexOf("name"),types=snapshot.snapshot.meta.node_types[0]!,counts=new Map<string,number>();
 for(let at=0;at<snapshot.nodes.length;at+=width){const type=types[snapshot.nodes[at+typeAt]!]!,name=snapshot.strings[snapshot.nodes[at+nameAt]!]!;if(type==="closure"||type==="object"||type==="native"||type==="code"){const key=type+" "+String(name).slice(0,80);counts.set(key,(counts.get(key)??0)+1);}}
 for(const [key,count] of [...counts].sort((left,right)=>right[1]-left[1]).slice(0,25))console.log("snap",count,key);}
await running.stop();rmSync(base,{recursive:true,force:true});
