import assert from "node:assert/strict";
import { readFile,writeFile } from "node:fs/promises";
import { join } from "node:path";
import Ajv from "ajv/dist/2020";
import { JSDOM } from "jsdom";
import { jsdomAssets } from "./ifc-jsdom-assets.ts";
import cases from "./ifc4x3-long-name-cases.json";
import schema from "./ifc4x3-long-name.schema.json";

assert.ok(new Ajv({strict:true}).compile(schema)(cases));
const assets=await jsdomAssets();
const dom=new JSDOM(assets.html,{url:"http://localhost/",pretendToBeVisual:true});
const win=dom.window;
for(const name of ["window","document","navigator","HTMLElement","HTMLInputElement","HTMLSelectElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"]){
 Object.defineProperty(globalThis,name,{configurable:true,value:(win as any)[name]});
}
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
class UnavailableWorker { constructor(){throw Error("Worker not available in jsdom");} }
Object.defineProperty(globalThis,"Worker",{configurable:true,value:UnavailableWorker});
let exported:Blob|undefined;
URL.createObjectURL=(blob:Blob)=>{exported=blob;return "blob:proof";};
URL.revokeObjectURL=()=>{};
win.HTMLAnchorElement.prototype.click=function(){};
const get=<T extends HTMLElement>(id:string)=>{const e=win.document.getElementById(id);assert.ok(e,id);return e as T;};
const expires=Date.now()+10_000;
async function wait(condition:()=>boolean,label:string){
 while(!condition()){
  if(Date.now()>expires)throw Error(label+" "+get("status").textContent);
  await new Promise(resolve=>setTimeout(resolve,5));
 }
}
const change=(select:HTMLSelectElement,value:string)=>{
 select.value=value;
 assert.equal(select.value,value,select.id+" cannot select "+value);
 select.dispatchEvent(new win.Event("change",{bubbles:true}));
};
try {
 const entry=await import(assets.entry);
 change(get<HTMLSelectElement>("language"),"en");
 entry.activateIfcEditor();
 const original=await readFile(join(import.meta.dirname,"ifc-wall-opening-authored.ifc"));
 const file=get<HTMLInputElement>("file"),save=get<HTMLButtonElement>("export"),select=get<HTMLSelectElement>("entity"),field=get<HTMLSelectElement>("field");
 const value=get<HTMLInputElement>("name"),apply=get<HTMLButtonElement>("apply"),unset=get<HTMLButtonElement>("unset"),undo=get<HTMLButtonElement>("undo"),redo=get<HTMLButtonElement>("redo");
 Object.defineProperty(file,"files",{configurable:true,value:[new File([original],"parity.ifc")]});
 file.dispatchEvent(new win.Event("change",{bubbles:true}));
 await wait(()=>!save.disabled,"Open IFC4.3");
 const download=async()=>{
  await wait(()=>!save.disabled,"Ready to download");
  exported=undefined;
  save.click();
  await wait(()=>!!exported,"Download");
  const bytes=Buffer.from(await exported!.arrayBuffer());
  await wait(()=>!save.disabled,"Download settled");
  return bytes;
 };
 for(const type of cases.refused){
  const option=[...select.options].find(x=>x.textContent?.endsWith(" "+type));
  assert.ok(option,type);
  change(select,option.value);
  assert.ok(![...field.options].some(option=>option.value==="longName"));
 }
 for(const row of cases.eligible){
  change(select,row.id);
  change(field,"longName");
  assert.equal(value.value,"");
  const before=original.toString();
  assert.equal(before.split(row.before).length,2);
  const target=Buffer.from(before.replace(row.before,row.after));
  value.value=row.value;
  apply.click();
  const actual=await download();
  assert.deepEqual(actual,target);
  await writeFile(join(import.meta.dirname,"🗑️generated","ifc4x3-long-name-"+row.id+".ifc"),actual);
  unset.click();assert.deepEqual(await download(),original);
  undo.click();assert.deepEqual(await download(),target);
  undo.click();assert.deepEqual(await download(),original);
  redo.click();assert.deepEqual(await download(),target);
  undo.click();assert.deepEqual(await download(),original);
 }
 for(const {value:text,accept} of cases.domain){
  value.value=text;
  apply.click();
  if(accept){
   const exported=await download();
   assert.ok(exported.includes(Buffer.from("'"+text+"'")));
   undo.click();
  } else {
   await wait(()=>get("status").textContent?.includes("Could not complete")===true,"Refusal");
  }
  assert.deepEqual(await download(),original);
 }
 await assets.verify();
 console.log(JSON.stringify({exactProject:true,exactSpatial:true,reversible:true,encodingRefusal:true}));
}finally{dom.window.close();}
