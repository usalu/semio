import {expect,test} from "bun:test";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import parity from "./ledger-parity.json" with {type:"json"};
import {listDeleteBatchesV1,newDeleteBatchIdV1,pruneDeleteBatchesV1,readDeleteBatchV1,readDeleteIntentsV1,trashHashesV1,writeDeleteBatchV1,writeDeleteIntentV1,deleteBatchDirectoryV1} from "../🗑️ledger/🟦️.ts";

test("ledger records intents and protects deleted blobs for the retention period",async()=>{
 const store=await mkdtemp(join(tmpdir(),"semio-ledger-"));
 try{
  const intent={version:1 as const,id:"intent-one",origin:"a",prefix:"src/a",maximum:4,wallMs:1000,untilMs:2000,reason:"refactor"};
  await writeDeleteIntentV1(store,intent);
  expect(await readDeleteIntentsV1(store,"a",1000)).toEqual([intent]);
  expect(await readDeleteIntentsV1(store,"a",2000)).toEqual([]);
  const id=newDeleteBatchIdV1(1000),hash="a".repeat(64),batch={version:1 as const,id,origin:"a",machine:"m",pid:1,reason:"within-limits" as const,wallMs:1000,count:1,sample:["src/a/file"]},rows=[{path:"src/a/file",base:hash,kind:"file" as const,executable:true}];
  await writeDeleteBatchV1(store,batch,rows);
  expect(await listDeleteBatchesV1(store,0)).toEqual([batch]);
  expect(await readDeleteBatchV1(store,"a",id)).toMatchObject({rows});
  const hashes:string[]=[]; await trashHashesV1(store,1001,hash=>hashes.push(hash)); expect(hashes).toEqual([hash]);
  expect(await pruneDeleteBatchesV1(store,1001)).toBe(0);
  expect(await pruneDeleteBatchesV1(store,1000+86400001)).toBe(1);
 }finally{await rm(store,{recursive:true,force:true});}
});

test("invalid records cannot authorize deletes or silently lose retained blobs",async()=>{
 const store=await mkdtemp(join(tmpdir(),"semio-ledger-"));
 try{
  await expect(writeDeleteIntentV1(store,{version:1,id:"intent-one",origin:"../a",prefix:"x",maximum:1,wallMs:1,untilMs:2,reason:""})).rejects.toThrow();
  const id=newDeleteBatchIdV1(1000);
  await writeDeleteBatchV1(store,{version:1,id,origin:"a",machine:"m",pid:1,reason:"within-limits" as const,wallMs:1000,count:1,sample:["x"]},[{path:"x",base:"b".repeat(64),kind:"file",executable:false}]);
  const file=join(deleteBatchDirectoryV1(store,"a"),id+".jsonl");
  await writeFile(file,(await readFile(file,"utf8")).replace("\"kind\":\"file\"","\"kind\":\"bad\""));
  await expect(trashHashesV1(store,1001,()=>{})).rejects.toThrow();
  expect(await pruneDeleteBatchesV1(store,1001)).toBe(0);expect(await pruneDeleteBatchesV1(store,1000+86400001)).toBe(1);
 }finally{await rm(store,{recursive:true,force:true});}
});

test("ledger rows validate as in the shared parity fixture of the Rust ledger",async()=>{
 const store=await mkdtemp(join(tmpdir(),"semio-ledger-"));
 try{
  for(const row of parity.cases){
   const id=newDeleteBatchIdV1(1000),write=writeDeleteBatchV1(store,{version:1,id,origin:parity.origin,machine:"m",pid:1,reason:"within-limits" as const,wallMs:1000,count:1,sample:[]},[row.row as never]);
   if(row.valid)await write;else await expect(write,row.name).rejects.toThrow();
  }
 }finally{await rm(store,{recursive:true,force:true});}
});