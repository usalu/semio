import {expect,test} from "bun:test";
import fixture from "../../../../../🏪️store/🌐️browser-store/🧪️tests/duplicate-identity.json" with {type:"json"};
import {duplicateBrowserDocumentV1,openBrowserDocumentCopyV1,openBrowserRetainedCopyV1,remintBrowserArchiveV1,waitForBrowserAbortV1} from "./🟦️.ts";

test("remints through a fresh native program and retires it",async()=>{
 let id="B",disposed=0,seen:number[]=[];
 const bytes=await remintBrowserArchiveV1({start:async()=>({
  identity:async()=>id, copy:async archive=>{seen=[...archive];}, archive:async()=>Uint8Array.from(fixture.copy),
  discard:async()=>{disposed++;},load:async()=>{},attach:async()=>true,publish:async()=>true,
 })},"s.draw",Uint8Array.from(fixture.source),new AbortController().signal);
 expect(seen).toEqual(fixture.source);expect([...bytes]).toEqual(fixture.copy);expect(disposed).toBe(1);
});

test("refuses an identity change and retires the program",async()=>{
 let id="B",disposed=0;
 await expect(remintBrowserArchiveV1({start:async()=>({
  identity:async()=>id,copy:async()=>{id="A";},archive:async()=>Uint8Array.from(fixture.copy),
  discard:async()=>{disposed++;},load:async()=>{},attach:async()=>true,publish:async()=>true,
 })},"s.draw",Uint8Array.from(fixture.source),new AbortController().signal)).rejects.toThrow("copy-identity-changed");
 expect(disposed).toBe(1);
});


test("aborting stops waiting even when the worker never answers",async()=>{
 const stop=new AbortController(),pending=new Promise<never>(()=>{});
 const waited=waitForBrowserAbortV1(pending,stop.signal);stop.abort();
 await expect(waited).rejects.toMatchObject({name:"AbortError"});
});


test("retained copy remints before publishing a held closure",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../🏪️store/🌐️browser-store/🟦️.ts");
 const {browserLibraryV1}=await import("../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),held=new Set<string>(),events:string[]=[];
 const library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async(_holder,hashes)=>{for(const hash of hashes)held.add(hash);return [];},acknowledge:async()=>{held.clear();}},()=>"copy");
 const result=await openBrowserRetainedCopyV1({start:async()=>({
  identity:async()=>"B",copy:async archive=>{events.push("copy");expect([...archive]).toEqual(fixture.source);},
  archive:async()=>Uint8Array.from(fixture.copy),discard:async()=>{events.push("discard");},load:async()=>{},
  attach:async(identity,key)=>{expect([identity,key]).toEqual(["B","copy"]);events.push("attach");return true;},publish:async()=>{events.push("publish");return true;},
 })},library,{name:"Copy",schema:"s.draw",archive:Uint8Array.from(fixture.source)},async hold=>{await hold("photo");},new AbortController().signal,()=>{events.push("kept");},async()=>true);
 expect(result).toBe("copy");expect(events).toEqual(["copy","kept","attach","publish"]);
 expect([...(await store.read("copy"))!.bytes]).toEqual(fixture.copy);expect(await store.references("copy")).toEqual(["photo"]);expect(held.has("photo")).toBe(true);
});


test("retained copy refuses a source retired during native remint",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../🏪️store/🌐️browser-store/🟦️.ts");
 const {browserLibraryV1}=await import("../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),held=new Set<string>();let current=true,discarded=false;
 const library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async(_holder,hashes)=>{for(const hash of hashes)held.add(hash);return [];},acknowledge:async()=>{held.clear();}},()=>"retired");
 await expect(openBrowserRetainedCopyV1({start:async()=>({identity:async()=>"B",copy:async()=>{},archive:async()=>{current=false;return Uint8Array.of(2);},discard:async()=>{discarded=true;},load:async()=>{},attach:async()=>true,publish:async()=>true})},library,{name:"Copy",schema:"s.draw",archive:Uint8Array.of(1)},async hold=>{await hold("photo");},new AbortController().signal,()=>{},async()=>true,()=>{if(!current)throw new Error("source-retired");})).rejects.toThrow("source-retired");
 expect(await library.list()).toEqual([]);expect(held.size).toBe(0);expect(discarded).toBe(true);
});


test("refused large copy leaves the saved source and its references intact",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../🏪️store/🌐️browser-store/🟦️.ts");
 const {browserLibraryV1}=await import("../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
 const {createHash}=await import("node:crypto");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()), held=new Set<string>(), events:string[]=[];
 const source=new Uint8Array(8*1024*1024+1);source[0]=65;source[source.length-1]=90;
 await store.create("source","Original","s.draw");
 expect((await store.write("source",source,null,{references:["photo"]})).ok).toBe(true);
 const digest=(bytes:Uint8Array)=>createHash("sha256").update(bytes).digest("hex");const before=digest((await store.read("source"))!.bytes);
 const library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async(_holder,hashes)=>{for(const hash of hashes)held.add(hash);return [];},acknowledge:async()=>{held.clear();}},()=>"copy");
 let kept=false;
 await expect(openBrowserRetainedCopyV1({start:async()=>({identity:async()=>"fresh",copy:async archive=>{expect(archive.length).toBe(source.length);events.push("copy");throw new Error("native-copy-refused");},archive:async()=>{throw new Error("unexpected archive");},discard:async()=>{events.push("discard");},load:async()=>{},attach:async()=>{events.push("attach");return true;},publish:async()=>{events.push("publish");return true;}})},library,{name:"Original",schema:"s.draw",archive:source},async hold=>{await hold("photo");},new AbortController().signal,()=>{kept=true;},async()=>true)).rejects.toThrow("native-copy-refused");
 expect(events).toEqual(["copy","discard"]);expect(kept).toBe(false);expect(held.size).toBe(0);
 expect((await library.list()).map(row=>row.id)).toEqual(["source"]);
 expect(digest((await store.read("source"))!.bytes)).toBe(before);expect(await store.references("source")).toEqual(["photo"]);
});


test("refused large saved-file copy leaves the original saved",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../🏪️store/🌐️browser-store/🟦️.ts");
 const {browserLibraryV1}=await import("../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
 const {createHash}=await import("node:crypto");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),bytes=new Uint8Array(8*1024*1024+1);bytes[0]=42;bytes[bytes.length-1]=91;
 await store.create("source","Original","s.draw");expect((await store.write("source",bytes,null)).ok).toBe(true);
 const digest=(value:Uint8Array)=>createHash("sha256").update(value).digest("hex"),before=digest((await store.read("source"))!.bytes),events:string[]=[];
 const library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>{}},()=>"copy");
 const file=await library.file("source");let kept=false;
 await expect(openBrowserDocumentCopyV1({start:async()=>({identity:async()=>"fresh",copy:async archive=>{expect(archive.length).toBe(bytes.length);events.push("copy");throw new Error("native-copy-refused");},archive:async()=>{throw new Error("unexpected archive");},discard:async()=>{events.push("discard");},load:async()=>{},attach:async()=>{events.push("attach");return true;},publish:async()=>{events.push("publish");return true;}})},library,file,new AbortController().signal,()=>{kept=true;},async()=>true)).rejects.toThrow("native-copy-refused");
 expect(events).toEqual(["copy","discard"]);expect(kept).toBe(false);expect((await library.list()).map(row=>row.id)).toEqual(["source"]);expect(digest((await store.read("source"))!.bytes)).toBe(before);
});

 test("library duplicate commits the fresh program result and preserves the source",async()=>{
 const {createBrowserStoreV1,memoryRecordStoreV1}=await import("../../../../../🏪️store/🌐️browser-store/🟦️.ts"),{browserLibraryV1}=await import("../../../../../🏪️store/🌐️browser-store/📚️library/🟦️.ts");
 const store=await createBrowserStoreV1(memoryRecordStoreV1()),events:string[]=[];await store.create("source","Source","s.draw");await store.write("source",Uint8Array.from(fixture.source),null,{schema:"s.draw"});
 const library=browserLibraryV1(store,{get:async()=>undefined,pin:async()=>{},hold:async()=>[],acknowledge:async()=>{}},()=>"copy");
 const id=await duplicateBrowserDocumentV1({start:async()=>({identity:async()=>"B",copy:async bytes=>{expect([...bytes]).toEqual(fixture.source);events.push("copy");},archive:async()=>Uint8Array.from(fixture.copy),discard:async()=>{events.push("discard");}})},library,"source","Copy",new AbortController().signal);
 expect(id).toBe("copy");expect(events).toEqual(["copy","discard"]);expect([...(await store.read("source"))!.bytes]).toEqual(fixture.source);expect([...(await store.read("copy"))!.bytes]).toEqual(fixture.copy);
 });
