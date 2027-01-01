/** 🧪 Verifies revision-local preview consumers share one native STEP read. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";

const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/texture.ts");
const {createIfcTexturePreviewSource}=await import(pathToFileURL(path).href);

test("one preview revision shares its original read across proof and texture consumers",async()=>{
 let reads=0;
 const changed=new Set([1001n]),source=createIfcTexturePreviewSource(async()=>{
  reads++;
  return "source revision";
 },changed);
 expect(reads).toBe(0);
 const proof=source.read(),texture=source.read();
 expect(texture).toBe(proof);
 expect(await Promise.all([proof,texture])).toEqual(["source revision","source revision"]);
 expect(reads).toBe(1);
 expect(source.changedRecords).toBe(changed);
 const next=createIfcTexturePreviewSource(async()=>{reads++;return "edited revision";});
 expect(await next.read()).toBe("edited revision");
 expect(reads).toBe(2);
});

test("cancelled reads stay bound to the ended preview operation",async()=>{
 let reads=0;
 const reason=Error("preview cancelled"),source=createIfcTexturePreviewSource(async()=>{reads++;throw reason;});
 const proof=source.read(),texture=source.read();
 await expect(proof).rejects.toBe(reason);
 await expect(texture).rejects.toBe(reason);
 expect(reads).toBe(1);
});
