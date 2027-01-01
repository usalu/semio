/** 🧪 Exercises positive texture frame binding with the actual represented type mesh. */
import {expect,test} from "bun:test";
import {makePositiveSolidFixture} from "./ifc-positive-solid-fixture.ts";
import {provePositiveTypeTexture} from "./ifc-positive-preview-proof.ts";
import {createPositiveEditorBridge} from "./ifc-positive-editor-bridge.ts";
import {parseIfc4x3Step} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step.ts";
import {previewIfc4x3Type} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/type-preview.ts";
import {drawPreview,previewProjection,type Point,type PreviewFace} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts";

test("frame-owned positive selection refuses stale and foreign image or pixels",async()=>{
 const source=await makePositiveSolidFixture(),mesh=(await previewIfc4x3Type(await parseIfc4x3Step(source),43n)).artifact![0]!;let live=true;const owner=(await provePositiveTypeTexture(source,mesh,{signal:new AbortController().signal,isCurrent:()=>live}))!;
 let pixels=new Uint8ClampedArray(16);const imageContext={createImageData:()=>({data:new Uint8ClampedArray(16)}),putImageData:(image:{data:Uint8ClampedArray})=>{pixels=image.data.slice()},getImageData:()=>({data:pixels})},prior=globalThis.document;Object.assign(globalThis,{document:{createElement:()=>({width:0,height:0,getContext:()=>imageContext})}});
 try{
 const frame={view:{meshes:[mesh],center:[0,0,0] as Point,radius:4},camera:{yaw:.25,pitch:.6,zoom:1,panX:0,panY:0},width:640,height:480,pixelRatio:1,selected:"",surfaceEdges:false,identify:()=>undefined};
 const bridge=createPositiveEditorBridge(mesh,owner)!;const ctx=new Proxy({miterLimit:10},{get:(target,key)=>key in target?Reflect.get(target,key):()=>{}}) as unknown as CanvasRenderingContext2D;let faces:PreviewFace[]=[];
 const frameWithTexture={...frame,retainSourceVertices:true,view:{...frame.view,textures:new Map([[mesh,bridge.texture]])}};const it=drawPreview(ctx,frameWithTexture,false,undefined,function*(v){faces=v;yield -1});for(let v=it.next();!v.done;v=it.next())if(v.value===-1)break;it.return([]);
 const guard=bridge.frame(frame,()=>live)!;const positive=faces.find(face=>guard.select(face)!==undefined)!;expect(positive).toBeDefined();expect(guard.select({...positive,texture:undefined})).toBeUndefined();expect(guard.select(positive)?.texture).toBe(bridge.texture);
 pixels[0]=0;expect(guard.select(positive)).toBeUndefined();pixels[0]=255;expect(guard.select(positive)).toBeUndefined();live=false;expect(bridge.frame(frame,()=>true)).toBeUndefined();
 }finally{Object.assign(globalThis,{document:prior});}
});
