import {test} from "bun:test";
import {expect} from "@playwright/test";
import {chromium, type Browser} from "playwright";
import {mkdtemp,rm,writeFile} from "node:fs/promises";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import vectors from "./ifc-recovery-journal-cases.json";
const host=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts");
const {serveStaticSite,closeStaticSite}=await import(pathToFileURL(host).href);
test("IndexedDB journal follows SQLite lifecycle and retains exact prior state",async()=>{
 const dir=await mkdtemp(join(import.meta.dirname,"🗑️generated","ifc-recovery-test-"));let browser:Browser|undefined;let server:any;
 try {
  const build=await Bun.build({entrypoints:[join(import.meta.dirname,"ifc-recovery-journal.ts")],target:"browser",format:"esm"});
  expect(build.success).toBe(true);expect(build.outputs.length).toBe(1);
  await writeFile(join(dir,"recovery.js"),await build.outputs[0]!.text(),{flag:"wx"});
  await writeFile(join(dir,"index.html"),"<!doctype html><title>Recovery test</title>",{flag:"wx"});
  const site=await serveStaticSite(dir);server=site.server;browser=await chromium.launch();const page=await browser.newPage();await page.goto(site.origin);
  const result=await page.evaluate(async rows=>{
   const journal=await import("/recovery.js");
   const named=await new Promise<IDBDatabase>((resolve,reject)=>{const request=indexedDB.open("semio-ifc-prototype-draft-history",1);request.onupgradeneeded=()=>request.result.createObjectStore("sentinel");request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error);});
   await new Promise<void>((resolve,reject)=>{const tx=named.transaction("sentinel","readwrite");tx.objectStore("sentinel").put("keep","key");tx.oncomplete=()=>resolve();tx.onabort=()=>reject(tx.error);});named.close();
   const lease=new AbortController().signal;
   const ref={sessionId:"s",sourceId:"source",generation:"g"},seed={version:1,edition:"IFC4X3_ADD2",filename:"model.ifc",source:new Blob(["original"]),commands:[]};
   const actual=[] as any[];
   for(const row of rows){let outcome="commit";try{
    if(row.action==="discard")await journal.discardRecovery(ref,row.expected);
    else await journal.appendRecovery(ref,row.expected,{id:row.batchId,commands:row.commands},row.action==="first"?seed:undefined,lease);
   }catch(error){const message=(error as Error).message;outcome=message.includes("retired")?"retired":message.includes("duplicate")?"duplicate":message.includes("conflict")?"conflict":message;}
    const listed=await journal.listRecoveries(null,100);actual.push({outcome,head:listed.entries.find((item:any)=>item.ref.sessionId==="s")?.head??null});
   }
   const other={sessionId:"other",sourceId:"src",generation:"gen"};
   const first=await journal.appendRecovery(other,null,{id:"one",commands:[{kind:"set",id:7n,value:"one"}]},{...seed,commands:["seed"]},lease);
   let collision=false;try{await journal.appendRecovery({...other,sourceId:"different"},null,{id:"collision",commands:["bad"]},seed,lease);}catch(error){collision=(error as Error).message.includes("stale-identity");}
   const controller=new AbortController();controller.abort();let aborted=false;try{await journal.appendRecovery(other,first.head,{id:"abort",commands:["bad"]},undefined,controller.signal);}catch{aborted=true;}
   let stale=false;try{await journal.discardRecovery({...other,generation:"wrong"},first.head);}catch(error){stale=(error as Error).message.includes("stale-identity");}
   const race=await Promise.allSettled([journal.appendRecovery(other,first.head,{id:"left",commands:["left"]},undefined,lease),journal.appendRecovery(other,first.head,{id:"right",commands:["right"]},undefined,lease)]);
   const success=race.filter(x=>x.status==="fulfilled") as PromiseFulfilledResult<any>[];const finalHead=success[0]?.value.head;
   const restored=await journal.readRecovery(other,finalHead),record=await journal.readRecoveryBatch(other,success[0]?.value.batchId);
   const beforeQuota=await journal.readRecovery(other,finalHead);
   const native=IDBDatabase.prototype.transaction;let quota=false;
   IDBDatabase.prototype.transaction=function(...args:any[]){if(this.name==="semio-ifc-prototype-recovery-journal-v1"&&args[1]==="readwrite")throw new DOMException("injected","QuotaExceededError");return native.apply(this,args as any);};
   try{await journal.appendRecovery(other,finalHead,{id:"quota",commands:["bad"]},undefined,lease);}catch(error){quota=(error as DOMException).name==="QuotaExceededError";}finally{IDBDatabase.prototype.transaction=native;}
   const afterQuota=await journal.readRecovery(other,finalHead);
   const nativeNow=Date.now;let clock=nativeNow()+100;Date.now=()=>clock;
   const ra={sessionId:"page-a",sourceId:"a",generation:"a"},rb={sessionId:"page-b",sourceId:"b",generation:"b"};
   let pageFirst:any,pageSecond:any;
   try{
    await journal.appendRecovery(ra,null,{id:"one",commands:["a"]},seed,lease);
    await journal.appendRecovery(rb,null,{id:"one",commands:["b"]},seed,lease);
    clock+=10;await journal.appendRecovery(ra,1,{id:"two",commands:["a2"]},undefined,lease);
    pageFirst=await journal.listRecoveries(null,1);await journal.discardRecovery(ra,2);
    pageSecond=await journal.listRecoveries(pageFirst.next,1);
   }finally{Date.now=nativeNow;}
   const namedAgain=await new Promise<IDBDatabase>((resolve,reject)=>{const request=indexedDB.open("semio-ifc-prototype-draft-history",1);request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error);});
   const sentinel=await new Promise<unknown>((resolve,reject)=>{const tx=namedAgain.transaction("sentinel","readonly"),request=tx.objectStore("sentinel").get("key");request.onsuccess=()=>resolve(request.result);request.onerror=()=>reject(request.error);});namedAgain.close();
   return {actual,aborted,stale,collision,fulfilled:success.length,rejected:race.filter(x=>x.status==="rejected").length,first: first.head,head:finalHead,commands:restored.commands.map((x:any)=>typeof x==="object"?{...x,id:String(x.id)}:x),source:await restored.source.text(),record:{batchId:record?.batchId,head:record?.head,first:record?.first,commands:record?.commands},pageFirst:pageFirst.entries[0]?.ref.sessionId,pageSecond:pageSecond.entries[0]?.ref.sessionId,quota,quotaPreserved:JSON.stringify(beforeQuota.commands,(_k,v)=>typeof v==="bigint"?String(v):v)===JSON.stringify(afterQuota.commands,(_k,v)=>typeof v==="bigint"?String(v):v),sentinel};
  },vectors);
  expect(result.actual).toEqual(vectors.map(row=>({outcome:row.result,head:row.head})));
  expect(result.aborted).toBe(true);expect(result.stale).toBe(true);expect(result.collision).toBe(true);expect(result.fulfilled).toBe(1);expect(result.rejected).toBe(1);
  expect(result.first).toBe(2);expect(result.head).toBe(3);expect(result.source).toBe("original");
  expect(result.commands[0]).toBe("seed");expect(result.commands[1]).toEqual({kind:"set",id:"7",value:"one"});
  expect(result.pageFirst).toBe("page-a");expect(result.pageSecond).toBe("page-b");
  expect(result.record.head).toBe(3);expect(result.record.first).toBe(3);expect(result.quota).toBe(true);expect(result.quotaPreserved).toBe(true);expect(result.sentinel).toBe("keep");
 } finally {await browser?.close();if(server)await closeStaticSite(server);await rm(dir,{recursive:true,force:true});}
},120000);
