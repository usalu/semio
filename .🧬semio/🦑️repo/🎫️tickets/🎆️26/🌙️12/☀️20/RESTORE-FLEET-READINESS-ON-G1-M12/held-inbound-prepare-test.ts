/** 🧪 Exercises held inbound preparation against real scan/hash ports in scratch. */
import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import {prepareHeldInboundV1} from "./held-inbound-prepare.ts";
const ticket=dirname(fileURLToPath(import.meta.url));
const fixture=JSON.parse(readFileSync(join(ticket,"held-inbound-prepare-cases.json"),"utf8"));
const area=mkdtempSync(join(ticket,"🗑️generated","held-prepare-")),tree=join(area,"tree"),store=join(area,"store");mkdirSync(tree);mkdirSync(store);
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
try{
 const heads:Record<string,{operation:"put";sha256:string}>={};
 for(const row of fixture.cases){const file=join(tree,row.path);writeFileSync(file,row.local);utimesSync(file,(Date.now()-60000)/1000,(Date.now()-60000)/1000);heads[row.path]={operation:"put",sha256:hash(row.head)};}
 heads["missing.txt"]={operation:"put",sha256:hash("absent")};
 const metadata=join(tree,"._custody");writeFileSync(metadata,"metadata sentinel\n");
 const boot=join(tree,".cache","f","boot");mkdirSync(boot,{recursive:true});
 const markerAtMs=Date.now();
 const marker=join(boot,"rebaseline.json"),request=join(tree,".cache","f","publication-hold.json"),fence=join(tree,".cache","f","publication-hold-fence.json");
 for(const file of [marker,request,fence])writeFileSync(file,JSON.stringify({version:1,held:true}));
 const storeFile=join(store,"authoritative-sentinel");writeFileSync(storeFile,"unchanged\n");
 const base={tree,ignore:"",heads,epoch:()=>"cut-1",pending:()=>0};
 const result=await prepareHeldInboundV1(base);
 assert.equal(result.epoch,"cut-1");assert.deepEqual(result.missing,["missing.txt"]);
 for(const row of fixture.cases){const actual=result.rows.find(item=>item.path===row.path);assert.equal(actual?.local,hash(row.local));assert.equal(actual?.head?.sha256,hash(row.head));assert.equal(actual?.matches,row.matches);assert((actual?.mtimeMs??Infinity)<markerAtMs);assert.equal(actual?.bytes,Buffer.byteLength(row.local));}
 await assert.rejects(prepareHeldInboundV1({...base,pending:()=>1}),/unsettled/);
 await assert.rejects(prepareHeldInboundV1({...base,maxEntries:1}),/entry bound/);
 const cancel=new AbortController();cancel.abort();await assert.rejects(prepareHeldInboundV1({...base,signal:cancel.signal}));
 let epoch="cut-1";await assert.rejects(prepareHeldInboundV1({...base,epoch:()=>epoch,afterHash:()=>{epoch="cut-2";}}),/changed input/);
 let once=false;await assert.rejects(prepareHeldInboundV1({...base,afterHash:(path)=>{if(!once){once=true;writeFileSync(join(tree,path),"concurrent write\n");}}}),/changed entry/);
 assert.equal(readFileSync(metadata,"utf8"),"metadata sentinel\n");assert.equal(readFileSync(storeFile,"utf8"),"unchanged\n");
 for(const file of [marker,request,fence])assert(existsSync(file));
 console.log("held inbound prepare: fixture compare, pending/bound/cancel/epoch/file-change refusals and custody passed");
}finally{rmSync(area,{recursive:true,force:true});}
