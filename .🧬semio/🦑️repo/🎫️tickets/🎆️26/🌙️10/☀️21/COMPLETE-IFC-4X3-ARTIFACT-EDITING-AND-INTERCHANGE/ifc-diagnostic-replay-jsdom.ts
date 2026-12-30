import assert from "node:assert/strict";
import {JSDOM} from "jsdom";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"),proto=resolve(root,"🧪️prototype");
const dom=new JSDOM(await readFile(resolve(proto,"index.html"),"utf8"),{url:"http://localhost/",pretendToBeVisual:true}),win=dom.window;
for(const key of ["window","document","navigator","HTMLElement","HTMLButtonElement","HTMLInputElement","HTMLSelectElement","HTMLTextAreaElement","HTMLFormElement","HTMLCanvasElement","Event","CustomEvent","Option","localStorage"])Object.defineProperty(globalThis,key,{configurable:true,value:(win as any)[key]??(key==="window"?win:undefined)});
Object.assign(globalThis,{devicePixelRatio:1,requestAnimationFrame:()=>1,cancelAnimationFrame:()=>{}});
(win.HTMLDialogElement.prototype as any).showModal=function(){this.open=true;};(win.HTMLDialogElement.prototype as any).close=function(){this.open=false;this.dispatchEvent(new win.Event("close"));};
const get=<T extends HTMLElement>(id:string)=>{const x=win.document.getElementById(id);if(!x)throw Error("missing #"+id);return x as T;},change=(x:HTMLSelectElement,v:string)=>{x.value=v;x.dispatchEvent(new win.Event("change",{bubbles:true}));};
const controller=new AbortController(),timeout=setTimeout(()=>controller.abort(),8000),wait=async(fn:()=>boolean,label:string)=>{while(!fn()){if(controller.signal.aborted)throw Error("timeout "+label+": "+get("status").textContent);await new Promise(r=>setTimeout(r,10));}};
try {
  if(process.env.IFC_REPLAY_OVERLAY==="1") (await import("./ifc-diagnostic-replay-overlay.ts")).register();
  const vectors=(await import("./ifc-diagnostic-replay-cases.json")).default;
  const Ajv=(await import("ajv/dist/2020")).default;
  const schema=(await import("./ifc-diagnostic-replay.schema.json")).default;
  assert.ok(new Ajv({strict:true}).validate(schema,vectors));
  const app=await import(process.env.IFC_REPLAY_PACKAGE ? resolve(process.env.IFC_REPLAY_PACKAGE,"app.js") : resolve(proto,"app.ts"));
  change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
  const original=await readFile(resolve(import.meta.dirname,"🗑️generated/r163-beam-diagnostics.ifc"),"utf8");
  const fixture=original.replace("ENDSEC;\nEND-ISO-10303-21;","#9910=IFCPROPERTYSINGLEVALUE('Reference',$,IFCIDENTIFIER('Before'),$);\n#9911=IFCPROPERTYSET('0PPPPPPPPPPPPPPPPPPPPP',$,'Pset',$,(#9910));\n#9912=IFCRELDEFINESBYPROPERTIES('0RRRRRRRRRRRRRRRRRRRRR',$,$,$,(#70),#9911);\nENDSEC;\nEND-ISO-10303-21;");
  assert.ok(fixture!==original,"could not augment diagnostic IFC fixture");
  const file=get<HTMLInputElement>("file");
  Object.defineProperty(file,"files",{configurable:true,value:[new File([fixture],"beam.ifc")]});
  file.dispatchEvent(new win.Event("change",{bubbles:true}));
  const entity=get<HTMLSelectElement>("entity");
  await wait(()=>[...entity.options].some(o=>o.value==="70"),"open");
  const diagnostics=get<HTMLDetailsElement>("diagnostics");
  diagnostics.open=true;diagnostics.dispatchEvent(new win.Event("toggle"));
  const button=(id:string)=>[...get("diagnostic-rows").querySelectorAll<HTMLButtonElement>("button")].find(node=>node.dataset.diagnosticId===id);
  await wait(()=>!!button("70"),"diagnostic");
  button("70")!.click();assert.equal(entity.value,"70");
  get<HTMLButtonElement>("inspect-properties").click();
  const selector=get<HTMLSelectElement>("property-selector");
  await wait(()=>[...selector.options].some(o=>o.value==="9910"),"property ready");
  change(selector,"9910");
  const controls={name:"name",header:"document-name",property:"property-value"} as const;
  const forms={header:"metadata-form",property:"property-form"} as const;
  for(const vector of vectors.cases){
    const value=get<HTMLInputElement|HTMLTextAreaElement>(controls[vector.control]),before=value.value;
    const initial=button("9900")!;
    value.value=vector.changed;
    value.dispatchEvent(new win.Event("input",{bubbles:true}));
    if(vector.control==="name") get<HTMLButtonElement>("apply").click();
    else get<HTMLFormElement>(forms[vector.control]).dispatchEvent(new win.Event("submit",{bubbles:true,cancelable:true}));
    await wait(()=>get("status").textContent?.startsWith("Ready")===true,"accepted "+vector.control);
    assert.ok(button("9900")&&!button("9900")!.disabled,"edit retains navigable findings for "+vector.control);
    assert.notEqual(button("9900"),initial);
    for(const direction of ["undo","redo"] as const){
      const obsolete=button("9900")!;
      const command=get<HTMLButtonElement>(direction);
      assert.equal(command.disabled,false,vector.control+" "+direction+" is available");
      command.click();
      await wait(()=>get("status").textContent?.startsWith("Ready")===true,vector.control+" "+direction);
      assert.equal(value.value,direction==="undo"?before:vector.changed);
      const current=button("9900");
      assert.ok(current&&!current.disabled,vector.control+" "+direction+" retains navigable findings");
      assert.notEqual(current,obsolete);
      obsolete.click();assert.equal(entity.value,"70","old diagnostic cannot select another entity");
    }
  }
  button("9900")!.click();assert.equal(entity.value,"9900");
  console.log(JSON.stringify({scenarios:vectors.cases.length,oldActionRefused:true,currentActionNavigates:true}));
}finally{clearTimeout(timeout);dom.window.close();}
