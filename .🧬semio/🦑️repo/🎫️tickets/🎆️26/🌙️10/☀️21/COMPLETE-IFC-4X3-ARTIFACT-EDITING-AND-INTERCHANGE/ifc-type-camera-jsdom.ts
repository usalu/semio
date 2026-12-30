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
  const cases=(await import("./ifc-type-camera-cases.json")).default;
  const schema=(await import("./ifc-type-camera.schema.json")).default;
  const Ajv=(await import("ajv/dist/2020")).default;
  assert.ok(new Ajv({strict:true}).validate(schema,cases));
  const appPath=resolve(proto,"app.ts");
  let source=await readFile(appPath,"utf8");
  if(process.env.IFC_TYPE_CAMERA_OVERLAY==="1")source=(await import("./ifc-type-camera-overlay.ts")).typeCameraSource(source);
  if(process.env.IFC_TYPE_CAMERA_OVERLAY==="merged")source=(await import("./ifc-standalone-r169-portable.ts")).updates.get(appPath)!;
  const marker="const viewport = connectViewportInput";
  assert.equal(source.split(marker).length,2);
  source=source.replace(marker,`(globalThis as any).__observeIfcTypeCamera=()=>({camera:{...camera},type:model?.typePreview?.view});\n`+marker);
  (await import("bun")).plugin({name:"type-camera-witness",setup(build){build.onLoad({filter:/app[.]ts$/},({path})=>path===appPath?{contents:source,loader:"ts",resolveDir:proto}:undefined);}});
  const app=await import(appPath);
  const {previewProjection}=await import(resolve(proto,"render.ts"));
  const observe=(globalThis as any).__observeIfcTypeCamera as ()=>{camera:Parameters<typeof previewProjection>[0]["camera"];type?:any};
  change(get<HTMLSelectElement>("language"),"en");app.activateIfcEditor();
  const file=get<HTMLInputElement>("file"), entity=get<HTMLSelectElement>("entity"), canvas=get<HTMLCanvasElement>("view");
  canvas.getBoundingClientRect=()=>({width:cases.width,height:cases.height,left:0,top:0,right:cases.width,bottom:cases.height,x:0,y:0,toJSON(){return {};}});
  const fixture=await readFile(resolve(import.meta.dirname,"🗑️generated/r168-polygonal-type.ifc"),"utf8");
  Object.defineProperty(file,"files",{configurable:true,value:[new File([fixture],"type.ifc")]});
  file.dispatchEvent(new win.Event("change",{bubbles:true}));
  await wait(()=>[...entity.options].some(o=>o.value==="4003"),"open");
  const button=get<HTMLButtonElement>("type-preview");
  for(const vector of cases.cases){
    change(get<HTMLSelectElement>("view-direction"),vector.direction);
    for(let i=0;i<vector.zoomSteps;i++)get<HTMLButtonElement>("plus").click();
    canvas.dispatchEvent(new win.KeyboardEvent("keydown",{key:"ArrowRight",shiftKey:true,bubbles:true,cancelable:true}));
    const placed=observe().camera;
    change(entity,"4003");
    button.click();
    await wait(()=>observe().type!==undefined,"type ready");
    const state=observe(), box=state.type.bounds, size=cases;
    assert.ok(box);
    const {project}=previewProjection({camera:state.camera,width:size.width,height:size.height,view:state.type});
    for(const x of [box.min[0],box.max[0]])for(const y of [box.min[1],box.max[1]])for(const z of [box.min[2],box.max[2]]){
      const [u,v]=project([x,y,z]);
      assert.ok(u>=0&&u<=size.width&&v>=0&&v<=size.height,"type bounds fit the viewport");
    }
    get<HTMLButtonElement>("right").click();
    get<HTMLButtonElement>("minus").click();
    if(vector.close==="return")button.click();
    else change(entity,"30");
    assert.equal(observe().type,undefined);
    assert.deepEqual(observe().camera,placed,"return retains exact placed zoom, pan and orientation");
  }
  console.log(JSON.stringify({scenarios:cases.cases.length,typeFits:true,placedCameraRestored:true}));
}finally{clearTimeout(timeout);dom.window.close();}
