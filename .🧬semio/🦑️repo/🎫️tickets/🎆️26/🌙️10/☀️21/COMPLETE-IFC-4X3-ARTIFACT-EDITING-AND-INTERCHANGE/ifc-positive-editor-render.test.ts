/** 🧪 Drives initial and cached native virtual render paths through a shared module graph. */
import {expect,test} from "bun:test";
import {dirname,resolve} from "node:path";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {currentPositiveEditorBase} from "./ifc-positive-editor-base.ts";
import {positiveEditorUpdates,renderPath} from "./ifc-positive-editor-overlay.ts";

test("native cached marked faces fail closed without current positive authority",async()=>{
 const updates=positiveEditorUpdates(currentPositiveEditorBase()),entry=resolve(import.meta.dirname,"ifc-positive-editor-render-entry.ts");
 const built=await Bun.build({entrypoints:[entry],target:"bun",plugins:[{name:"positive-render-overlay",setup(builder){builder.onLoad({filter:/[.]ts$/},({path})=>updates.has(path)?{contents:updates.get(path)!,loader:"ts",resolveDir:dirname(path)}:undefined);}}]});expect(built.success).toBe(true);
 const api=await import("data:text/javascript;base64,"+Buffer.from(await built.outputs[0]!.text()).toString("base64"));
 const source=await makePositiveSolidFixture(),mesh=(await api.previewIfc4x3Type(await api.parseIfc4x3Step(source),43n)).artifact[0];let live=true;const owner=await api.provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>live});
 let pixels=new Uint8ClampedArray(16),draws=0,fills=0;const imageContext={createImageData:()=>({data:new Uint8ClampedArray(16)}),putImageData:(image:{data:Uint8ClampedArray})=>{pixels=image.data.slice()},getImageData:()=>({data:pixels})},prior=globalThis.document;Object.assign(globalThis,{document:{createElement:()=>({width:0,height:0,getContext:()=>imageContext})}});
 try{
 const context=new Proxy({miterLimit:10,drawImage:()=>{draws++},fill:()=>{fills++}},{get:(target,key)=>key in target?Reflect.get(target,key):()=>{}}) as unknown as CanvasRenderingContext2D;
 const frame={view:{meshes:[mesh],center:[0,0,0],radius:4},camera:{yaw:.25,pitch:.6,zoom:1,panX:0,panY:0},width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined};
 const bridge=api.createPositiveEditorBridge(mesh,owner),positive=bridge.frame(frame,()=>live),iterator=api.drawPreview(context,{...frame,positive},false);let next;do{next=iterator.next()}while(!next.done);const faces=next.value;expect(faces).toHaveLength(12);expect(draws).toBe(6);expect(fills).toBe(6);
 draws=0;fills=0;for(const _ of api.paintPreviewFaces(context,faces,frame)){}expect(draws).toBe(0);expect(fills).toBe(12);
 draws=0;fills=0;frame.camera.yaw+=.1;for(const _ of api.paintPreviewFaces(context,faces,{...frame,positive})){}expect(draws).toBe(0);expect(fills).toBe(12);
 frame.camera.yaw-=.1;draws=0;fills=0;live=false;for(const _ of api.paintPreviewFaces(context,faces,{...frame,positive})){}expect(draws).toBe(0);expect(fills).toBe(12);
 }finally{Object.assign(globalThis,{document:prior});}
});
