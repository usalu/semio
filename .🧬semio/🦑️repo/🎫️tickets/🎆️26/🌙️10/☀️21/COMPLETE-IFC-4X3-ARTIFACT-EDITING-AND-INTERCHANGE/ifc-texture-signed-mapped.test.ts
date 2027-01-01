/** 🧪 Checks the actual installed texture pipeline with legal mapped occurrence ownership. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import {RepeatWrapping,Texture,Vector2} from "three";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {sourceFile} from "./ifc-texture-identity-overlay.ts";
import {makeSignedMappedTextureFixture} from "./ifc-texture-signed-mapped-fixture.ts";
import cases from "./ifc-texture-signed-cases.json";
import schema from "./ifc-texture-signed.schema.json";

const io=dirname(sourceFile);
const {prepareTextures}=await import(pathToFileURL(resolve(dirname(appPath),"texture.ts")).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);

test("signed texture coordinates and native map identity reach the placed occurrence",async()=>{
 const context={createImageData:(width:number,height:number)=>({data:new Uint8ClampedArray(width*height*4)}),putImageData(){}};
 Object.defineProperty(globalThis,"document",{value:{createElement:()=>({getContext:()=>context})},configurable:true});
 try {
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  for(const vector of cases.cases.slice(0,2)){
   const source=await makeSignedMappedTextureFixture(vector),snapshot=await parseIfc4x3Step(source);
   const preview=await extractIfc4x3Triangles(snapshot),mesh=preview.artifact?.find((row:any)=>row.entityId===48n&&row.productId===1001n);
   expect(mesh?.indices).toEqual([0,1,2,0,2,3]);
   const result=await prepareTextures(snapshot,[mesh],{},{read:async()=>source}),texture=result.textures.get(mesh);
   expect(result.refused).toBe(false);
   expect(texture?.repeatBoth).toBe(true);
   const corners=[0,1,3,0,3,2].map(index=>vector.coordinates[index]!.map(uv=>uv*(vector.scale??1)));
   expect(texture?.corners.map((row:number[])=>row.map(uv=>uv/2))).toEqual(corners);
   const oracle=new Texture();oracle.wrapS=RepeatWrapping;oracle.wrapT=RepeatWrapping;oracle.flipY=false;
   for(const [u,v] of corners){
    const wrapped=oracle.transformUv(new Vector2(u,v));
    if(u!<0||u!>1)expect(wrapped.x).toBe(u!-Math.floor(u!));
    if(v!<0||v!>1)expect(wrapped.y).toBe(v!-Math.floor(v!));
   }
  }
 }finally{Reflect.deleteProperty(globalThis,"document");}
});
