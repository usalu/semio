/** 🧪 Checks mixed wrap through the real virtual texture preparer and clipped painter. */
import assert from "node:assert/strict";
import {expect,test} from "bun:test";
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {sourceFile} from "./ifc-texture-identity-overlay.ts";
import {captureR372Predecessor,readR372Ordinary} from "./ifc-r372-source-cut.ts";
import {mixedEditorUpdates,mixedRenderPath,mixedTexturePath} from "./ifc-mixed-editor-overlay.ts";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import cases from "./ifc-texture-signed-cases.json";

const base=captureR372Predecessor(readR372Ordinary);
assert.ok(base);
const updates=mixedEditorUpdates(base);
plugin({name:"mixed-editor-atlas-test",setup(builder){
 builder.onLoad({filter:/[/\\](?:texture|render)[.]ts$/u},({path})=>{
  const contents=updates.get(path);
  return contents&&[mixedTexturePath,mixedRenderPath].includes(path)?{contents,loader:"ts",resolveDir:dirname(path)}:undefined;
 });
}});
const {prepareTextures}=await import(pathToFileURL(mixedTexturePath).href);
const {paintTexture}=await import(pathToFileURL(mixedRenderPath).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(dirname(sourceFile),"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(dirname(sourceFile),"geometry.ts")).href);

test("mixed repeat reaches the native mapped texture painter and keeps a per-canvas pattern",async()=>{
 const copies:Uint8ClampedArray[]=[];
 const mock={createElement:()=>({getContext:()=>({createImageData:(width:number,height:number)=>({data:new Uint8ClampedArray(width*height*4)}),putImageData(image:{data:Uint8ClampedArray}){copies.push(image.data);}})})};
 Object.defineProperty(globalThis,"document",{value:mock,configurable:true});
 try {
  const vector=cases.cases.find(row=>!row.repeatT&&row.scale===null)!;
  const original=await makeSignedMappedTextureFixture(vector);
  for(const axis of ["s","t"] as const){
   const source=axis==="s"?original:original.replace("#57=IFCPIXELTEXTURE(.T.,.F.,","#57=IFCPIXELTEXTURE(.F.,.T.,");
   const snapshot=await parseIfc4x3Step(source),world=await extractIfc4x3Triangles(snapshot);
   const mesh=world.artifact?.find((row:any)=>row.entityId===48n&&row.productId===1001n);
   const result=await prepareTextures(snapshot,[mesh],{},{read:async()=>source}),texture=result.textures.get(mesh);
   expect(result.refused).toBe(false);
   expect(texture.mixed?.axis).toBe(axis);
   expect(texture.repeatBoth).toBeUndefined();
   expect([texture.image.width,texture.image.height]).toEqual(axis==="s"?[2,6]:[7,2]);
   const modes:string[]=[];let balance=0;
   const canvas={save(){balance++;},restore(){balance--;},clip(){},setTransform(){},translate(){},fillRect(){},
    createPattern(_:unknown,mode:string){modes.push(mode);return {};},
   };
   const points=[[1,1,1],[9,1,1],[9,9,1]];
   expect(paintTexture(canvas,points,texture,0)).toBe(true);
   expect(paintTexture(canvas,points,texture,0)).toBe(true);
   expect(modes).toEqual([axis==="s"?"repeat-x":"repeat-y"]);
   expect(balance).toBe(0);
  }
  expect(copies.map(bytes=>bytes.length)).toEqual([48,56]);
 }finally{Reflect.deleteProperty(globalThis,"document");}
});
