import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import {createHash,webcrypto} from "node:crypto";
import vector from "./import-observer-vectors.json";
import {observeBrowserImportsV1} from "./import-observer.ts";

test("passive picker and reader observations preserve bytes and status",async()=>{
 const dom=new JSDOM("<!doctype html><body><div role='status'></div></body>",{runScripts:"outside-only"});
 const win=dom.window;
 Object.defineProperty(win.crypto,"subtle",{value:webcrypto.subtle});
 const emitted:string[]=[];win.console.debug=(...values:unknown[])=>emitted.push(values.join(" "));
 const expected=new win.ArrayBuffer(vector.bytes.length);
 new Uint8Array(expected).set(vector.bytes);
 const read=Promise.resolve(expected);
 Object.defineProperty(win.Blob.prototype,"arrayBuffer",{configurable:true,writable:true,value(){return read}});
 win.eval(`(${observeBrowserImportsV1.toString()})()`);
 const input=win.document.createElement("input");input.type="file";
 const file=new win.File([Uint8Array.from(vector.bytes)],vector.filename);
 Object.defineProperty(input,"files",{value:[file]});input.dispatchEvent(new win.Event("change"));
 expect(file.arrayBuffer()).toBe(read);
 expect(Array.from(new Uint8Array(await file.arrayBuffer()))).toEqual(vector.bytes);
 const reader=new win.FileReader();
 const bytes=await new Promise<number[]>((resolve,reject)=>{reader.onload=()=>resolve(Array.from(new Uint8Array(reader.result as ArrayBuffer)));reader.onerror=()=>reject(reader.error);reader.readAsArrayBuffer(file)});
 expect(bytes).toEqual(vector.bytes);
 const cancelled=new win.FileReader();cancelled.readAsArrayBuffer(file);cancelled.abort();
 win.document.querySelector("[role=status]")!.textContent=vector.status;
 await new Promise(resolve=>setTimeout(resolve,0));
 const events=(win as any).__semioImportDiagnostics as {kind:string;detail:unknown}[];
 for(const kind of vector.events)expect(events.some(event=>event.kind===kind)).toBe(true);
 expect(events.some(event=>event.kind==="reader-abort")).toBe(true);
 expect(events.find(event=>event.kind==="file-array-buffer-load")?.detail).toEqual({name:vector.filename,bytes:vector.bytes.length});
 expect(emitted.length).toBe(events.length);
 expect(events.find(event=>event.kind==="picker-change")?.detail).toEqual([{name:vector.filename,size:vector.bytes.length}]);
 expect(events.find(event=>event.kind==="status")?.detail).toBe(vector.status);
 dom.window.close();
});


test("FileReader reports the exact application-read bytes using the neutral fixture and Node hash oracle",async()=>{
 const dom=new JSDOM("<!doctype html><body></body>",{runScripts:"outside-only"});
 const win=dom.window;
 Object.defineProperty(win.crypto,"subtle",{value:webcrypto.subtle});
 win.console.debug=()=>{};
 win.eval(`(${observeBrowserImportsV1.toString()})()`);
 const file=new win.File([Uint8Array.from(vector.bytes)],vector.filename);
 const reader=new win.FileReader();
 const bytes=await new Promise<number[]>((resolve,reject)=>{reader.onload=()=>resolve(Array.from(new Uint8Array(reader.result as ArrayBuffer)));reader.onerror=()=>reject(reader.error);reader.readAsArrayBuffer(file)});
 expect(bytes).toEqual(vector.bytes);
 const expected=createHash("sha256").update(Uint8Array.from(vector.bytes)).digest("hex");
 const events=(win as any).__semioImportDiagnostics as {kind:string;detail:unknown}[];
 for(let i=0;i<100&&!events.some(event=>event.kind==="reader-array-buffer-sha256");i++)await new Promise(resolve=>setTimeout(resolve,5));
 expect(events.find(event=>event.kind==="reader-array-buffer-sha256")?.detail).toEqual({name:vector.filename,bytes:vector.bytes.length,sha256:expected});
 dom.window.close();
});


test("the app FileReader hashes a Blob slice with the exact fixture bytes",async()=>{
 const dom=new JSDOM("<!doctype html><body></body>",{runScripts:"outside-only"});const win=dom.window;
 Object.defineProperty(win.crypto,"subtle",{value:webcrypto.subtle});win.console.debug=()=>{};
 win.eval(`(${observeBrowserImportsV1.toString()})()`);
 const file=new win.File([Uint8Array.from(vector.bytes)],vector.filename),reader=new win.FileReader();
 const bytes=await new Promise<number[]>((resolve,reject)=>{reader.onload=()=>resolve(Array.from(new Uint8Array(reader.result as ArrayBuffer)));reader.onerror=()=>reject(reader.error);reader.readAsArrayBuffer(file.slice(0,file.size))});
 expect(bytes).toEqual(vector.bytes);
 const events=(win as any).__semioImportDiagnostics as {kind:string;detail:unknown}[];
 for(let i=0;i<100&&!events.some(e=>e.kind==="reader-array-buffer-sha256");i++)await new Promise(resolve=>setTimeout(resolve,5));
 expect(events.find(e=>e.kind==="reader-array-buffer-sha256")?.detail).toEqual({bytes:vector.bytes.length,sha256:createHash("sha256").update(Uint8Array.from(vector.bytes)).digest("hex")});dom.window.close();
});
