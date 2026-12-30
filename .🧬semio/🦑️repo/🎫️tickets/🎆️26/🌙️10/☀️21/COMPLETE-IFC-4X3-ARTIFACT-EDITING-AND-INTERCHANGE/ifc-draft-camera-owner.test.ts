/** 🧭 Checks the local draft camera contract against the authored schema. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import Ajv from "ajv/dist/2020.js";
import vectors from "./ifc-draft-camera-cases.json";
import vectorSchema from "./ifc-draft-camera-cases.schema.json";

const draftDirectory=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const {captureIfcDraft,ifcDraftStorageEncoding}=await import(resolve(draftDirectory,"draft-store.ts"));
const ownerSchema=(await import(resolve(draftDirectory,"draft-store.schema.json"))).default;
const original={version:1,edition:"IFC4X3_ADD2",source:new Blob(["retained IFC"]),filename:"wall.ifc",commands:[]};
test("local camera storage agrees with the independent schema",()=>{
  const ajv=new Ajv({strict:false});
  expect(ajv.validate(vectorSchema,vectors)).toBe(true);
  const admit=ajv.compile(ownerSchema);
  for(const vector of vectors){
    const value="camera" in vector?{...original,camera:structuredClone(vector.camera)}:original;
    expect(admit(value),vector.name).toBe(vector.accept);
    if(!vector.accept){
      expect(()=>captureIfcDraft(value),vector.name).toThrow();
      continue;
    }
    const captured=captureIfcDraft(value);
    expect(captured.camera,vector.name).toEqual("camera" in vector?vector.camera:undefined);
    if(captured.camera&&"camera" in value){
      expect(captured.camera).not.toBe(value.camera);
      (value.camera as {zoom:number}).zoom=10;
      expect(captured.camera.zoom).not.toBe(10);
    }
    expect(captured.source).toBe(original.source);
  }
  expect(()=>captureIfcDraft({...original,camera:{yaw:0,pitch:NaN,zoom:1,panX:0,panY:0}})).toThrow();
});

test("chunked source storage retains the explicit camera and honors cancellation",async()=>{
  const camera={yaw:0,pitch:Math.PI/2,zoom:1.2,panX:0.2,panY:-0.3};
  const source=new Blob([new Uint8Array(300000).map((_,index)=>index%251)],{type:"application/x-ifc"});
  const input={...original,source,camera};
  const encoded=await ifcDraftStorageEncoding.encode(captureIfcDraft(input));
  const recovered=ifcDraftStorageEncoding.restore(encoded);
  expect(recovered.camera).toEqual(camera);
  expect(recovered.source.type).toBe(source.type);
  expect(await recovered.source.bytes()).toEqual(await source.bytes());
  const controller=new AbortController();
  const reason=new DOMException("draft storage cancelled","AbortError");
  const work=ifcDraftStorageEncoding.encode(captureIfcDraft(input),controller.signal,()=>controller.abort(reason));
  await expect(work).rejects.toBe(reason);
});
