/** 🧪 Checks signed authored UVs through the normal placed and type texture preparation. */
import {expect,test} from "bun:test";
import {createRequire} from "node:module";
import {dirname,resolve} from "node:path";
import {pathToFileURL} from "node:url";
import Ajv from "ajv";
import {RepeatWrapping,Texture,Vector2} from "three";
import {plugin} from "bun";
import {sourceFile} from "./ifc-texture-identity-overlay.ts";
import {appPath} from "./ifc-keyboard-snapshot-overlay.ts";
import {candidateUpdates as updates} from "./ifc-standalone-r370-portable.ts";
import {makeSignedTextureFixture} from "./ifc-texture-signed-fixture.ts";
import {assertWebIfcIntegrityV1} from "./native-source-webifc-integrity.ts";
import lock from "./ifc-webifc-oracle-lock.json";
import schema from "./ifc-texture-signed.schema.json";
import cases from "./ifc-texture-signed-cases.json";

const dir=dirname(appPath), texturePath=resolve(dir,"texture.ts"), io=dirname(sourceFile);
plugin({name:"signed-texture-preparation",setup(builder){
 builder.onLoad({filter:/[/\\](?:texture|texture-compose)[.]ts$/u},({path})=>{
  const contents=updates.get(path);
  return contents&&[texturePath,sourceFile].includes(path)?{contents,loader:"ts",resolveDir:dirname(path)}:undefined;
 });
}});
const {prepareTextures}=await import(pathToFileURL(texturePath).href);
const {parseIfc4x3Step}=await import(pathToFileURL(resolve(io,"step.ts")).href);
const {extractIfc4x3Triangles}=await import(pathToFileURL(resolve(io,"geometry.ts")).href);
const {previewIfc4x3Type}=await import(pathToFileURL(resolve(io,"type-preview.ts")).href);

let canaries=0;
const documentMock={createElement(){
 canaries++;
 return {width:0,height:0,getContext:()=>({createImageData:(width:number,height:number)=>({data:new Uint8ClampedArray(width*height*4)}),putImageData(){}})};
}};
test("actual IFC preview preserves signed repeated coordinates on both entry points",async()=>{
 Object.defineProperty(globalThis,"document",{value:documentMock,configurable:true});
 try {
  expect(new Ajv({strict:true}).validate(schema,cases)).toBe(true);
  for(const vector of cases.cases)for(const placed of [false,true]){
   const source=await makeSignedTextureFixture(vector,placed),snapshot=await parseIfc4x3Step(source);
   const preview=placed?await extractIfc4x3Triangles(snapshot):await previewIfc4x3Type(snapshot,43n);
   const mesh=preview.artifact?.find((row:any)=>row.entityId===48n);
   expect(mesh).toBeDefined();
   const prior=canaries;
   const result=await prepareTextures(snapshot,[mesh],{}, {read:async()=>source});
   const texture=result.textures.get(mesh);
   expect(!!texture).toBe(vector.accepted);
   expect(canaries-prior).toBe(vector.accepted?1:0);
   if(!texture){expect(result.refused).toBe(true);expect(result.findings.some((row:any)=>row.code==="texture.preview-corners")).toBe(true);continue}
   expect(texture.repeatBoth??false).toBe(vector.pattern);
   expect(result.refused).toBe(false);
   const expected=[0,1,3,0,3,2].map(index=>vector.coordinates[index]!.map(uv=>uv*(vector.scale??1)));
   expect(texture.corners.map((row:number[])=>row.map(uv=>uv/2))).toEqual(expected);
   const oracle=new Texture();oracle.wrapS=RepeatWrapping;oracle.wrapT=RepeatWrapping;oracle.flipY=false;
   for(const [u,v] of expected){
    const wrapped=oracle.transformUv(new Vector2(u,v));
    if(u<0||u>1)expect(wrapped.x).toBe(u-Math.floor(u));
    if(v<0||v>1)expect(wrapped.y).toBe(v-Math.floor(v));
   }
  }
 }finally{Reflect.deleteProperty(globalThis,"document");}
});

test("independent WebIFC reads the same asymmetric signed authored coordinates and repeats",async()=>{
 const pkg=resolve(import.meta.dirname,"🗑️generated/web-ifc-proof");
 for(const name of Object.keys(lock.files))assertWebIfcIntegrityV1(name,new Uint8Array(await Bun.file(resolve(pkg,name)).arrayBuffer()));
 const apiModule=createRequire(resolve(pkg,"package.json"))(resolve(pkg,"web-ifc-api-node.js"));
 const api=new apiModule.IfcAPI();await api.Init();
 const vector=cases.cases[0]!,source=await makeSignedTextureFixture(vector,true),model=api.OpenModel(new TextEncoder().encode(source));
 try {
  expect(api.GetLine(model,53).TexCoordsList.map((row:any[])=>row.map(value=>value.value))).toEqual(vector.coordinates);
  const texture=api.GetLine(model,57);expect(texture.RepeatS.value).toBe(true);expect(texture.RepeatT.value).toBe(true);
  expect(api.GetLine(model,58).Scale.value).toBe(vector.scale);
 } finally {api.CloseModel(model);api.Dispose();}
});
