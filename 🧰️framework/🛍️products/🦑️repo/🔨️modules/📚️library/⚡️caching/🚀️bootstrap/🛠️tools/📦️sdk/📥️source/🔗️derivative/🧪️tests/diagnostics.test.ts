import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{derivativeChanged as change}from"../🟦️.ts";
import corpus from"./🔣️.json";

test("derivative source refusal names the changed fixture and physical fields",()=>{
 const path=corpus.sealedCapture.files[0]!.path,db=new Database(":memory:"),before={dev:1n,ino:2n,size:3n,mtimeNs:4n,ctimeNs:5n,mode:6n} as unknown as import("node:fs").BigIntStats,after={...before,ino:7n,ctimeNs:8n} as unknown as import("node:fs").BigIntStats;
 try{const rows=db.query("select field from (select 'ino' field, 2 old, 7 new union all select 'ctimeNs', 5, 8) where old != new").all() as {field:string}[];expect((change(path,"directory",before,after) as Error).message).toBe(`Original derivative source changed: ${JSON.stringify(path)} (directory; ${rows.map(row=>row.field).join(", ")})`);expect((change(path,"file",before,after) as Error).message).toBe(`Original derivative source changed: ${JSON.stringify(path)} (file; ino)`);}finally{db.close();}
});

