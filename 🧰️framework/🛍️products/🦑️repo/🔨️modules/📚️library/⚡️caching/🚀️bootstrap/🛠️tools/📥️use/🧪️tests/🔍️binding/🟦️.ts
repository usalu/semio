import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{captureNxToolingGraphBindingV1,verifyNxToolingPatchImagesV1,requireNxIndexedBytesV1,withBoundNxToolingGraphV1}from"../../🟦️.ts";
import schema from"../../🧬️schema/🔍️graph-binding.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};

test("toolkit graph binding refuses an invented witness and validates closed data",async()=>{
 const ajv=new Ajv({strict:true}),db=new Database(":memory:");try{
  expect(ajv.validate(schema,fixture.binding)).toBe(true);db.exec("CREATE TABLE identity(value TEXT)");db.query("INSERT INTO identity VALUES (?)").run(fixture.binding.graphCache);expect(db.query<{matches:number},[string]>("SELECT value = ? matches FROM identity").get("f".repeat(64))!.matches).toBe(0);
  await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:nx-binding",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{const control=createIssuedResourceControlV1(original,"fixture:nx-binding",0);let body=0;const forged={identity:fixture.binding.tooling,toolkitRoot:"/fake"} as never;
   await expect(verifyNxToolingPatchImagesV1(forged,control)).rejects.toThrow("original-live-nx-toolkit-witness-required");await expect(captureNxToolingGraphBindingV1(forged,control)).rejects.toThrow("original-live-nx-toolkit-witness-required");await expect(withBoundNxToolingGraphV1(forged,{...fixture.binding,version:1 as const},control,async()=>{body++;})).rejects.toThrow("original-live-nx-toolkit-witness-required");expect(body).toBe(0);
  });
 }finally{db.close();}
});


test("indexed Nx bytes must match both extent and the independent SHA-256 digest",()=>{
 const row=fixture.indexedFile,bytes=new TextEncoder().encode(row.contents),db=new Database(":memory:");try{db.exec("CREATE TABLE content(value BLOB)");db.query("INSERT INTO content VALUES (?)").run(bytes);expect(db.query<{size:number},[]>("SELECT length(value) size FROM content").get()!.size).toBe(row.bytes);expect(()=>requireNxIndexedBytesV1(row,bytes)).not.toThrow();expect(()=>requireNxIndexedBytesV1(row,new TextEncoder().encode("fiXture\n"))).toThrow();expect(()=>requireNxIndexedBytesV1({...row,bytes:row.bytes+1},bytes)).toThrow();}finally{db.close();}
});
