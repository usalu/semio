import assert from "node:assert/strict";
import Ajv from "ajv/dist/2020";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {createRequire} from "node:module";
import {resolve} from "node:path";
import vectors from "./ifc-measure-property-cases.json";
import {makeMeasureFixture} from "./ifc-measure-property-fixture.ts";
import schema from "./ifc-measure-property.schema.json";
assert.equal(new Ajv({strict:true}).compile(schema)(vectors),true);
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};(win.HTMLAnchorElement.prototype as any).click=function(){};
let exported:Blob|undefined;const previousCreate=URL.createObjectURL,previousRevoke=URL.revokeObjectURL;URL.createObjectURL=(blob:Blob)=>{exported=blob;return "blob:captured";};URL.revokeObjectURL=()=>{};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing #"+id);return x as T;},change=(x:HTMLSelectElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("change",{bubbles:true}));};
const timeout=AbortSignal.timeout(12000),wait=async(fn:()=>boolean,label:string)=>{while(!fn()){if(timeout.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try{
 if(process.env.IFC_MEASURE_PROPERTY_OVERLAY==="1")(await import("./ifc-measure-property-overlay.ts")).register();
 const app=await import(resolve(proto,"app.ts"));change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
 const source=await makeMeasureFixture();
 const file=get<HTMLInputElement>("file"),entity=get<HTMLSelectElement>("entity");Object.defineProperty(file,"files",{configurable:true,value:[new File([source],"measure.ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));await wait(()=>[...entity.options].some(o=>o.value===vectors.product),"open");change(entity,vectors.product);
 const inspect=get<HTMLButtonElement>("inspect-properties"),selector=get<HTMLSelectElement>("property-selector");inspect.click();await wait(()=>!inspect.disabled,"inspect");
 assert.deepEqual(vectors.properties.filter(row=>![...selector.options].some(o=>o.value===row.id)).map(row=>row.type),[],"both measure types must be inspectable");
 for(const [index,row] of vectors.properties.entries()){assert.ok([...selector.options].some(o=>o.value===row.id),row.type+" must be inspectable: "+[...selector.options].map(o=>o.value));change(selector,row.id);const value=get<HTMLInputElement>("property-number");assert.equal(value.value,row.before);assert.match(get("property-type").textContent!,new RegExp(row.unit));assert.equal(value.readOnly,false);if(index===0){value.value="bad";value.dispatchEvent(new win.Event("input",{bubbles:true}));get<HTMLFormElement>("property-form").dispatchEvent(new win.Event("submit",{bubbles:true,cancelable:true}));await wait(()=>get("status").textContent?.startsWith("Could not complete")===true,"invalid refusal");assert.equal(get<HTMLButtonElement>("undo").disabled,true);assert.equal(value.value,"bad");}value.value=row.after;value.dispatchEvent(new win.Event("input",{bubbles:true}));get<HTMLFormElement>("property-form").dispatchEvent(new win.Event("submit",{bubbles:true,cancelable:true}));await wait(()=>!get<HTMLButtonElement>("undo").disabled&&!get<HTMLButtonElement>("property-apply").disabled&&value.value===row.after,"apply "+row.type);}
 const number=get<HTMLInputElement>("property-number"),last=vectors.properties[1]!;get<HTMLButtonElement>("undo").click();await wait(()=>number.value===last.before,"undo");get<HTMLButtonElement>("redo").click();await wait(()=>number.value===last.after,"redo");change(selector,"9915");assert.equal(number.readOnly,true);assert.equal(get<HTMLButtonElement>("property-apply").disabled,true);
 get<HTMLButtonElement>("export").click();await wait(()=>!!exported,"export");const output=await exported!.text();
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof"),web=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js")),api=new web.IfcAPI();await api.Init();const before=api.OpenModel(Buffer.from(source)),after=api.OpenModel(Buffer.from(output));
 try{for(const row of vectors.properties){const id=Number(row.id),a=api.GetRawLineData(before,id),b=api.GetRawLineData(after,id);assert.equal(typeof web[row.type],"number");assert.equal(a.arguments[2].typecode,web[row.type]);assert.equal(b.arguments[2].typecode,web[row.type]);assert.equal(api.GetLine(before,id).NominalValue.value,Number(row.before));assert.equal(api.GetLine(after,id).NominalValue.value,Number(row.after));}const normalize=(value:any):any=>Array.isArray(value)?value.map(normalize):value&&typeof value==="object"?Object.fromEntries(Object.entries(value).map(([k,v])=>[k,k==="value"&&value.type===4&&typeof v==="string"?Number(v):normalize(v)])):value;const ids=api.GetAllLines(before),afterIds=api.GetAllLines(after);assert.equal(ids.size(),afterIds.size());for(let i=0;i<ids.size();i++){const id=ids.get(i),old=api.GetRawLineData(before,id),next=api.GetRawLineData(after,id);if(vectors.properties.some(row=>Number(row.id)===id))old.arguments[2]=next.arguments[2];assert.deepEqual(normalize(old),normalize(next),"record #"+id);}}finally{api.CloseModel(before);api.CloseModel(after);}
 console.log(JSON.stringify({properties:vectors.properties.length,webIfc:true,unrelatedPreserved:true}));
}finally{URL.createObjectURL=previousCreate;URL.revokeObjectURL=previousRevoke;dom.window.close();}
