import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {mkdir,open,rm,symlink,writeFile} from "node:fs/promises";
import {dirname,join} from "node:path";
import {createTestScratchDirectoryV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🎛️execution/🟦️.ts";
import {semioOutputsDigestV1} from "../../🟦️.ts";
import {SemioStoreV1} from "../🟦️.ts";
import fixture from "./lookup-physical.json" with {type:"json"};
import contract from "./lookup-physical.schema.json" with {type:"json"};

test("local action lookup admits only a regular bounded physical entry",async()=>{
 expect(new Ajv().validate(contract,fixture)).toBe(true);
 const root=createTestScratchDirectoryV1("semio-entry"),store=new SemioStoreV1(join(root,"store")),db=new Database(":memory:"),key="a".repeat(64),path=store.entry(key),entry={version:1,key,task:"p:test",files:[],digest:semioOutputsDigestV1([])};
 try{
  const oracle=db.query("SELECT ?1 = char(114,101,103,117,108,97,114) AS hit");
  for(const row of fixture.cases){
   expect(Boolean((oracle.get(row.kind) as {hit:number}).hit)).toBe(row.hit);
   await rm(path,{recursive:true,force:true});await mkdir(dirname(path),{recursive:true});
   if(row.kind==="regular")await writeFile(path,JSON.stringify(entry));
   if(row.kind==="directory")await mkdir(path);
   if(row.kind==="symlink"){const target=join(root,"entry.json");await writeFile(target,JSON.stringify(entry));try{await symlink(target,path);}catch(error){if(process.platform==="win32"&&(error as NodeJS.ErrnoException).code==="EPERM")continue;throw error;}}
   expect(Boolean(await store.lookup(key)),row.kind).toBe(row.hit);
  }
  await rm(path,{recursive:true,force:true});
  const sparse=await open(path,"w");try{await sparse.truncate(268435457);}finally{await sparse.close();}
  expect(await store.lookup(key)).toBeUndefined();
  await rm(path,{force:true});await writeFile(path,new Uint8Array([255]));expect(await store.lookup(key)).toBeUndefined();
  const controller=new AbortController();controller.abort();
  await expect(store.lookup(key,undefined,controller.signal)).rejects.toThrow();
 }finally{db.close();await rm(root,{recursive:true,force:true});}
});
