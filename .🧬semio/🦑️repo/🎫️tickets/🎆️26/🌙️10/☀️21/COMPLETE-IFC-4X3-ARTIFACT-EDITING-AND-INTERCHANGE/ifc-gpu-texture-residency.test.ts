/** 🧪 Verifies bounded WebGL texture residency without assuming mutable canvases are stable. */
import Ajv from "ajv";
import {expect,test} from "bun:test";
import vector from "./ifc-gpu-texture-residency-case.json";
import schema from "./ifc-gpu-texture-residency-case.schema.json";
import {createGpuTextureResidency,markOwnedViewportTexture} from "./ifc-gpu-texture-residency.ts";

type Image={width:number;height:number};
function resources(){
 let created=0;
 const deleted:number[]=[];
 const cache=createGpuTextureResidency<Image,number>(vector.budget,id=>deleted.push(id));
 const upload=()=>++created;
 return {cache,upload,deleted,allocations:()=>created};
}

test("immutable editor canvases reuse uploads, while ordinary mutable inputs last one frame",()=>{
 expect(new Ajv({strict:true}).validate(schema,vector)).toBe(true);
 const {cache,upload,deleted,allocations}=resources(),image={...vector.main};
 markOwnedViewportTexture(image);
 const first=cache.begin(),firstHandle=first.acquire(image,upload);
 expect(first.acquire(image,upload)).toBe(firstHandle);
 first.close();
 const second=cache.begin();
 expect(second.acquire(image,upload)).toBe(firstHandle);
 second.close();
 expect(allocations()).toBe(vector.allocations.immutable);
 const mutable={...vector.other};
 for(let index=0;index<vector.allocations.unownedFrames;index++){
  const frame=cache.begin();
  const resource=frame.acquire(mutable,upload);
  expect(frame.acquire(mutable,upload)).toBe(resource);
  frame.close();
  expect(deleted).toContain(resource!);
 }
 expect(allocations()).toBe(vector.allocations.immutable+vector.allocations.unownedFrames);
 cache.dispose();
});

test("in-flight versions stay leased while idle textures are evicted within the byte grant",()=>{
 const {cache,upload,deleted}=resources(),primary={...vector.main},other={...vector.other};
 markOwnedViewportTexture(primary);markOwnedViewportTexture(other);
 const old=cache.begin(),oldHandle=old.acquire(primary,upload);
 markOwnedViewportTexture(primary);
 const current=cache.begin(),currentHandle=current.acquire(primary,upload);
 expect(currentHandle).not.toBe(oldHandle);
 expect(current.acquire(other,upload)).toBeUndefined();
 expect(deleted).toEqual([]);
 old.close();old.close();
 expect(deleted).toEqual([oldHandle!]);
 expect(current.acquire(other,upload)).toBeDefined();
 current.close();
 const alternate={...vector.other};markOwnedViewportTexture(alternate);
 const third=cache.begin();
 expect(third.acquire(alternate,upload)).toBeDefined();
 expect(deleted.length).toBe(1+vector.expectedDisposalsAfterEviction);
 third.close();
 cache.dispose();
});

test("dimension changes retire the recorded version and disposal releases each handle once",()=>{
 const {cache,upload,deleted}=resources(),image={...vector.main};
 markOwnedViewportTexture(image);
 const first=cache.begin(),firstHandle=first.acquire(image,upload);first.close();
 image.width++;
 const second=cache.begin(),secondHandle=second.acquire(image,upload);
 expect(secondHandle).not.toBe(firstHandle);
 expect(deleted).toEqual([firstHandle!]);
 cache.dispose();cache.dispose();second.close();
 expect(deleted).toEqual([firstHandle!,secondHandle!]);
 expect(cache.begin().acquire(image,upload)).toBeUndefined();
});

test("an interrupted upload releases its grant, and live handles prevent oversubscription",()=>{
 const deleted:number[]=[];
 const cache=createGpuTextureResidency<Image,number>(64,id=>deleted.push(id),1);
 const first=cache.begin(),second=cache.begin(),image={width:4,height:4},other={width:1,height:1};
 expect(()=>first.acquire(image,()=>{throw Error("upload failed");})).toThrow("upload failed");
 expect(first.acquire(image,()=>7)).toBe(7);
 expect(second.acquire(other,()=>8)).toBeUndefined();
 expect(deleted).toEqual([]);
 first.close();
 expect(second.acquire(other,()=>8)).toBe(8);
 second.close();
 expect(deleted).toEqual([7,8]);
 cache.dispose();
});
