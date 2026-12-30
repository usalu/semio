import assert from "node:assert/strict";
import Ajv from "ajv/dist/2020";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import vectors from "./ifc-locale-draft-cases.json";
import schema from "./ifc-locale-draft.schema.json";
assert.equal(new Ajv({strict:true}).compile(schema)(vectors),true);
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing #"+id);return x as T;},change=(x:HTMLSelectElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("change",{bubbles:true}));},enter=(x:HTMLInputElement|HTMLTextAreaElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("input",{bubbles:true}));};
const timeout=AbortSignal.timeout(12000),wait=async(fn:()=>boolean,label:string)=>{while(!fn()){if(timeout.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try{
 if(process.env.IFC_LOCALE_DRAFT_OVERLAY==="1")(await import("./ifc-locale-draft-overlay.ts")).register();
 const app=await import(resolve(proto,"app.ts"));change(get<HTMLSelectElement>("language"),vectors.languages[0]!);app.activateIfcEditor();
 let source=await readFile(resolve(root,"📚️examples/🎬️demo/🏗️.ifc"),"utf8");
 const extra=Array.from({length:300},(_,i)=>`#${10000+i}=IFCWALL('0${String(i+1).padStart(21,"0")}',$,'Extra',$,$,$,$,$,.NOTDEFINED.);`).join("\n");
 source=source.replace(/ENDSEC;\s*END-ISO-10303-21;/,"#9910=IFCPROPERTYSINGLEVALUE('First',$,IFCREAL(1.),$);\n#9911=IFCPROPERTYSINGLEVALUE('Second',$,IFCREAL(2.),$);\n#9912=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'Pset',$,(#9910,#9911));\n#9913=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#16),#9912);\n"+extra+"\nENDSEC;\nEND-ISO-10303-21;");
 const file=get<HTMLInputElement>("file"),entity=get<HTMLSelectElement>("entity");Object.defineProperty(file,"files",{configurable:true,value:[new File([source],"wall.ifc")]});file.dispatchEvent(new win.Event("change",{bubbles:true}));
 await wait(()=>[...entity.options].some(o=>o.value===vectors.entity),"open");change(entity,vectors.entity);
 get<HTMLButtonElement>("inspect-geometry").click();await wait(()=>!get<HTMLFormElement>("extrusion-form").hidden,"geometry");
 get<HTMLButtonElement>("inspect-properties").click();const property=get<HTMLSelectElement>("property-selector");await wait(()=>[...property.options].some(o=>o.value===vectors.property),"property");change(property,vectors.property);
 const field=get<HTMLSelectElement>("field"),name=get<HTMLTextAreaElement>("name"),number=get<HTMLInputElement>("property-number"),depth=get<HTMLInputElement>("extrusion-depth"),placement=get<HTMLInputElement>("placement-x"),rotation=get<HTMLInputElement>("rotation-degrees");
 enter(name,vectors.name);enter(number,vectors.propertyValue);enter(depth,vectors.depth);enter(placement,vectors.placement);enter(rotation,vectors.rotation);
 const firstPage=get("search-result").textContent;get<HTMLButtonElement>("search-next").click();const searchPage=get("search-result").textContent;assert.notEqual(searchPage,firstPage);
 const fieldOption=field.selectedOptions[0],propertyOption=property.selectedOptions[0],entityOption=entity.selectedOptions[0],label=get("placement-label").textContent;
 for(const language of vectors.languages.slice(1)){change(get<HTMLSelectElement>("language"),language);assert.equal(name.value,vectors.name);assert.equal(number.value,vectors.propertyValue);assert.equal(depth.value,vectors.depth);assert.equal(placement.value,vectors.placement);assert.equal(rotation.value,vectors.rotation);assert.equal(property.value,vectors.property);assert.equal(field.selectedOptions[0],fieldOption);assert.equal(property.selectedOptions[0],propertyOption);assert.equal(entity.selectedOptions[0],entityOption);assert.equal(get("search-result").textContent,searchPage);if(language==="de")assert.notEqual(get("placement-label").textContent,label);}
 console.log(JSON.stringify({languages:vectors.languages,fieldsPreserved:true,optionIdentity:true}));
}finally{dom.window.close();}
