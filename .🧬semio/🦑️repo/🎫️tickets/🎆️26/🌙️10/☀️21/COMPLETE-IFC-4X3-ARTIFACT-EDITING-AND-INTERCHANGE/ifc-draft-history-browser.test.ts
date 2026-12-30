/** 🧪️ Verifies same-origin IndexedDB history transactions across two pages. */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdir,mkdtemp,readFile,rm} from "node:fs/promises";
import {fileURLToPath} from "node:url";
import {join} from "node:path";
import Ajv from "ajv/dist/2020.js";
import {chromium} from "playwright";
import schema from "./ifc-draft-history.schema.json";
import vectors from "./ifc-draft-history-cases.json";
import documentCases from "./ifc-draft-documents-cases.json";

let server:ReturnType<typeof Bun.serve>,origin:string;
beforeAll(async()=>{
 const build=await Bun.build({entrypoints:[fileURLToPath(new URL("./ifc-draft-history-browser-harness.ts",import.meta.url))],target:"browser"});
 if(!build.success)throw Error(build.logs.join("\n"));const script=await build.outputs[0]!.text();
 server=Bun.serve({hostname:"127.0.0.1",port:0,fetch(request){return new URL(request.url).pathname==="/draft-history.js"?new Response(script,{headers:{"content-type":"text/javascript"}}):new Response("<!doctype html><title>Draft history</title>",{headers:{"content-type":"text/html"}});}});
 origin=server.url.origin;
});
afterAll(()=>{server?.stop(true);});

test("two tabs compare and append atomically with document-isolated history",async()=>{
 expect(vectors.schemaVersion).toBe(1);const validate=new Ajv({strict:false}).compile(schema);
 expect(vectors.cases.find(row=>row.id==="first")?.next).toBe(1);
 expect(vectors.cases.find(row=>row.id==="next")?.next).toBe(2);
 expect(vectors.cases.find(row=>row.id==="stale-tab")?.conflict).toBe(true);
 const generated=fileURLToPath(new URL("./🗑️generated/",import.meta.url));await mkdir(generated,{recursive:true});
 const profile=await mkdtemp(join(generated,"draft-history-browser-"));
 const context=await chromium.launchPersistentContext(profile,{headless:true});try{
  const first=await context.newPage(),second=await context.newPage();await Promise.all([first.goto(origin),second.goto(origin)]);
  const initial=await first.evaluate(async()=>{const api=await import(String("/draft-history.js"));return api.append("doc_A",null,{version:1,edition:"IFC4X3_ADD2",source:new Blob([new Uint8Array([0,13,10,255])],{type:"application/step"}),filename:"original.ifc",commands:[{id:16,value:"before"}]},10);});
  expect(validate(initial)).toBe(true);expect(initial.revision).toBe(1);
  const attempt=(page:typeof first,name:string)=>page.evaluate(async filename=>{const api=await import(String("/draft-history.js"));try{return {ok:true,value:await api.append("doc_A",1,{version:1,edition:"IFC4",source:new Blob([filename]),filename,commands:[]},11)};}catch(error){return{ok:false,name:(error as Error).name};}},name);
  const results=await Promise.all([attempt(first,"one.ifc"),attempt(second,"two.ifc")]);
  expect(results.filter(x=>x.ok).length).toBe(1);expect(results.filter(x=>!x.ok).map(x=>x.name)).toEqual(["DraftConflict"]);
  const data=await second.evaluate(async()=>{const api=await import(String("/draft-history.js"));const rows=await api.list("doc_A",10),old=await api.read("doc_A",1);if(!old)throw Error("missing original");
   const other=await api.append("doc_B",null,{version:1,edition:"IFC2X3",source:new Blob(["other"]),filename:"other.ifc",commands:[]},12);
   await api.append("doc_C",null,{version:1,edition:"IFC4",source:new Blob(["third"]),filename:"third.ifc",commands:[]},12);
   const page1=await api.documents(1),page2=await api.documents(1,page1.next),page3=await api.documents(1,page2.next);
   const originalOpenCursor = IDBObjectStore.prototype.openCursor;
   IDBObjectStore.prototype.openCursor = function (...args) {
     if (this.name === "entries") throw Error("History list fetched complete draft payloads");
     return originalOpenCursor.apply(this, args);
   };
   let limited;
   try { limited = await api.list("doc_A", 1, 2); }
   finally { IDBObjectStore.prototype.openCursor = originalOpenCursor; }
   let nullRefused=false;try{await api.read("doc_A",null as unknown as number);}catch{nullRefused=true;}
   const otherNext=await api.append("doc_B",1,{version:1,edition:"IFC2X3",source:new Blob(["next"]),filename:"next.ifc",commands:[]},13);
   const aborted=new AbortController();aborted.abort();let refused=false;try{await api.append("doc_A",2,{version:1,edition:"IFC4",source:new Blob(["cancel"]),filename:"cancel.ifc",commands:[]},13,aborted.signal);}catch{refused=true;}
   return{rows,old:{filename:old.filename,type:old.source.type,bytes:[...new Uint8Array(await old.source.arrayBuffer())],commands:old.commands},other,otherNext,pages:[page1,page2,page3],limited,nullRefused,refused,after:await api.list("doc_A",10),otherRows:await api.list("doc_B",10)};
  });
  expect(data.rows.map((row:any)=>row.revision)).toEqual([2,1]);expect(data.rows.every((row:any)=>validate(row))).toBe(true);
  expect(data.rows[0].filename).toBe(results.find(x=>x.ok)?.value?.filename);
  expect(data.old).toEqual({filename:"original.ifc",type:"application/step",bytes:[0,13,10,255],commands:[{id:16,value:"before"}]});
  expect(data.pages.map((page:any)=>page.documents.map((row:any)=>row.documentId))).toEqual(documentCases.pages);
  expect(data.pages[0].next).toEqual({createdAtMs:12,documentId:"doc_C"});expect(data.pages[2].next).toBeNull();
  expect(data.other.revision).toBe(1);expect(data.otherNext.revision).toBe(2);expect(data.otherRows.map((row:any)=>row.revision)).toEqual([2,1]);
  expect(data.limited).toEqual([data.rows[1]]);
  expect(data.nullRefused).toBe(true);expect(data.refused).toBe(true);expect(data.after).toEqual(data.rows);
  const bytes = await first.evaluate(async () => {
    const api = await import(String("/draft-history.js"));
    const add = IDBObjectStore.prototype.add;
    const transaction = IDBDatabase.prototype.transaction;
    const draft = { version: 1, edition: "IFC4", source: new Blob([new Uint8Array([0, 7, 255])], { type: "application/step" }), filename: "fallback.ifc", commands: [] };
    const progress: Array<[number, number]> = [];
    let strict = 0, rejectedBlobs = 0, cancelled = false;
    IDBObjectStore.prototype.add = function (value, key) {
      if (this.name === "entries" && value?.source instanceof Blob) {
        ++rejectedBlobs;
        throw new DOMException("Test engine cannot clone blobs", "DataCloneError");
      }
      return add.call(this, value, key);
    };
    IDBDatabase.prototype.transaction = function (...args) {
      if (args[1] === "readwrite" && args[2]?.durability === "strict") ++strict;
      return transaction.apply(this, args);
    };
    try {
      await api.append("doc_Fallback", null, draft, 14, undefined, (done: number, total: number) => progress.push([done, total]));
      const abort = new AbortController();
      try {
        await api.append("doc_Cancelled", null, draft, 15, abort.signal, () => abort.abort());
      } catch (error) {
        cancelled = (error as Error).name === "AbortError";
      }
      const restored = await api.read("doc_Fallback", 1);
      return {
        bytes: [...new Uint8Array(await restored.source.arrayBuffer())],
        type: restored.source.type, progress, strict, rejectedBlobs, cancelled,
        savedRevisions: (await api.list("doc_Fallback", 10)).map((row: { revision: number }) => row.revision),
        cancelledRevisions: await api.list("doc_Cancelled", 10),
      };
    } finally {
      IDBObjectStore.prototype.add = add;
      IDBDatabase.prototype.transaction = transaction;
    }
  });
  expect(bytes).toEqual({
    bytes: [0, 7, 255], type: "application/step", progress: [[3, 3]], strict: 3, rejectedBlobs: 2,
    cancelled: true, savedRevisions: [1], cancelledRevisions: [],
  });
 }finally{await context.close();await rm(profile,{recursive:true,force:true});}
},30_000);
