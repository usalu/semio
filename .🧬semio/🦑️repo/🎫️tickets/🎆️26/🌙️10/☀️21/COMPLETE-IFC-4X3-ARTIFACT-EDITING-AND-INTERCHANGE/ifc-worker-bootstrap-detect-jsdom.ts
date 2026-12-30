import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {JSDOM} from "jsdom";
import {jsdomAssets} from "./ifc-jsdom-assets.ts";
const assets=await jsdomAssets(),dom=new JSDOM(assets.html,{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
const prior=globalThis.Worker;let request:any,active:any,terminated=false,streams=0;
class StubWorker {onmessage:any=null;onerror:any=null;onmessageerror:any=null;constructor(){active=this;}postMessage(data:any){if(data.kind==="detect-ready")queueMicrotask(()=>this.onmessage?.({data:{kind:"detect-ready"}}));else request=data;}terminate(){terminated=true;}}
Object.defineProperty(globalThis,"Worker",{configurable:true,value:StubWorker});
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort("watchdog"),6000);
const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);if(!e)throw Error("missing "+id);return e as T;};
const wait=async(f:()=>boolean)=>{while(!f()){controller.signal.throwIfAborted();await new Promise(r=>setTimeout(r,10));}};
try {
 const entry=await import(assets.entry),language=get<HTMLSelectElement>("language");language.value="en";language.dispatchEvent(new win.Event("change",{bubbles:true}));entry.activateIfcEditor();
 const text="ISO-10303-21;HEADER;/*"+"x".repeat(900000)+"*/FILE_DESCRIPTION((''),'2;1');FILE_NAME('model.ifc','',(''),(''),'','','');FILE_SCHEMA(('IFC4'));ENDSEC;DATA;ENDSEC;END-ISO-10303-21;";
 const source=new File([text],"fixture.ifc",{type:"application/x-ifc"}),originalStream=source.stream.bind(source);
 Object.defineProperty(source,"stream",{value:()=>{streams++;return originalStream();}});
 const input=get<HTMLInputElement>("file");Object.defineProperty(input,"files",{configurable:true,value:[source]});input.dispatchEvent(new win.Event("change",{bubbles:true}));
 await wait(()=>!!request);assert.equal(request.kind,"detect");assert.equal(request.source,source);assert.equal(streams,0);
 get<HTMLButtonElement>("cancel").click();await wait(()=>terminated);await wait(()=>get("status").textContent?.includes("Cancelled")===true);assert.equal(streams,0);
 assert.equal(streams,0);
 const checks=[
  ["work-limit","Der IFC-Header überschreitet das Verarbeitungslimit","The IFC header exceeds the parsing limit"],
  ["unsupported","Das IFC-Schema wird nicht unterstützt oder ist mehrdeutig","The IFC schema is unsupported or ambiguous"],
  ["malformed","Der IFC-Header ist fehlerhaft","The IFC header is malformed"],
  ["encoding","Die IFC-Datei enthält ungültiges UTF-8","The IFC file contains invalid UTF-8"]
 ];
 for(const [languageCode,index] of [["de",1],["en",2]] as const){
  language.value=languageCode;language.dispatchEvent(new win.Event("change",{bubbles:true}));
  for(const entry of checks){
   await wait(()=>!input.disabled);request=undefined;terminated=false;
   const fresh=new File(["ISO-10303-21;HEADER;"],"next.ifc",{type:"application/x-ifc"});
   Object.defineProperty(input,"files",{configurable:true,value:[fresh]});input.dispatchEvent(new win.Event("change",{bubbles:true}));await wait(()=>!!request);
   active.onmessage({data:{kind:"progress",phase:"edition-detect",completed:2,total:10}});
   assert.ok(get("status").textContent?.includes(languageCode==="de"?"IFC-Header wird gelesen":"Reading IFC header"));
   active.onmessage({data:{kind:"progress",phase:"edition-header",completed:3,total:10}});
   assert.ok(get("status").textContent?.includes(languageCode==="de"?"IFC-Header wird geprüft":"Checking IFC header"));
   active.onmessage({data:{kind:"detect-error",reason:entry[0],detail:"private parser detail"}});
   await wait(()=>get("status").textContent?.includes(entry[index]!)===true);
   assert.ok(!get("status").textContent?.includes("private parser detail"));
  }
 }
 language.value="de";language.dispatchEvent(new win.Event("change",{bubbles:true}));await wait(()=>!input.disabled);request=undefined;
 const invalid=new File([Uint8Array.from([73,83,79,255])],"invalid.ifc",{type:"application/x-ifc"});
 Object.defineProperty(input,"files",{configurable:true,value:[invalid]});input.dispatchEvent(new win.Event("change",{bubbles:true}));await wait(()=>!!request);
 active.onmessage({data:{kind:"detect-error",reason:"malformed",detail:"synthetic parse error"}});
 await wait(()=>get("status").textContent?.includes("Die IFC-Datei enthält ungültiges UTF-8")===true);
 console.log(JSON.stringify({detectedSourceIsOriginal:true,fullDecodeStreamsBeforeAndAfterCancel:streams,localizedCases:8,progressPhases:2,invalidEncodingPrecedence:true}));
}finally{clearTimeout(timeout);Object.defineProperty(globalThis,"Worker",{configurable:true,value:prior});dom.window.close();}
