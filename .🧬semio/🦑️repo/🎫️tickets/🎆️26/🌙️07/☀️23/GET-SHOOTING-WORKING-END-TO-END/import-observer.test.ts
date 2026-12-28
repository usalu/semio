import {expect,test} from "bun:test";
import {JSDOM} from "jsdom";
import vector from "./import-observer-vectors.json";
import {observeBrowserImportsV1} from "./import-observer.ts";

test("passive picker and reader observations preserve bytes and status",async()=>{
 const dom=new JSDOM("<!doctype html><body><div role='status'></div></body>",{runScripts:"outside-only"});
 const win=dom.window;
 const emitted:string[]=[];win.console.debug=(...values:unknown[])=>emitted.push(values.join(" "));
 win.eval(`(${observeBrowserImportsV1.toString()})()`);
 const input=win.document.createElement("input");input.type="file";
 const file=new win.File([Uint8Array.from(vector.bytes)],vector.filename);
 Object.defineProperty(input,"files",{value:[file]});input.dispatchEvent(new win.Event("change"));
 const reader=new win.FileReader();
 const bytes=await new Promise<number[]>((resolve,reject)=>{reader.onload=()=>resolve(Array.from(new Uint8Array(reader.result as ArrayBuffer)));reader.onerror=()=>reject(reader.error);reader.readAsArrayBuffer(file)});
 expect(bytes).toEqual(vector.bytes);
 const cancelled=new win.FileReader();cancelled.readAsArrayBuffer(file);cancelled.abort();
 win.document.querySelector("[role=status]")!.textContent=vector.status;
 await new Promise(resolve=>setTimeout(resolve,0));
 const events=(win as any).__semioImportDiagnostics as {kind:string;detail:unknown}[];
 for(const kind of vector.events)expect(events.some(event=>event.kind===kind)).toBe(true);
 expect(events.some(event=>event.kind==="reader-abort")).toBe(true);
 expect(emitted.length).toBe(events.length);
 expect(events.find(event=>event.kind==="picker-change")?.detail).toEqual([{name:vector.filename,size:vector.bytes.length}]);
 expect(events.find(event=>event.kind==="status")?.detail).toBe(vector.status);
 dom.window.close();
});
