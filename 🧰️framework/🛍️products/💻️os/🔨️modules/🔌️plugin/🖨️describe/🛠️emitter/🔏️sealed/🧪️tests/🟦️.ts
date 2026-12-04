import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {mkdtempSync,writeFileSync,rmSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import {assertSealedFilesV1} from "../🟦️.ts";

const sha=(bytes:string)=>createHash("sha256").update(bytes).digest("hex");
const digest=async(path:string)=>{try{return sha(readFileSync(path,"utf8"));}catch{return undefined;}};

/** 🔏️ A sealed descriptor compiler stays valid while unrelated live files move on and refuses only its own drift, naming path and both digests. Target `🛠️emitter/🔏️sealed/🧪️tests/🟦️.ts`. */
test("sealed verification ignores live files, accepts the intact set and names path with both digests on drift",async()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-")),binary=join(root,"semio-plugin-describe"),index=join(root,"index.json"),live=join(root,"live-source.rs");
 try{
  writeFileSync(binary,"binary");writeFileSync(index,"index");writeFileSync(live,"v1");
  const sealed=[{path:binary,sha256:sha("binary")},{path:index,sha256:sha("index")}];
  await assertSealedFilesV1(sealed,digest);
  writeFileSync(live,"v2");await assertSealedFilesV1(sealed,digest);
  writeFileSync(binary,"tampered");
  const failure=await assertSealedFilesV1(sealed,digest).then(()=>undefined,error=>error as Error);
  expect(failure?.message).toContain(binary);expect(failure?.message).toContain(sha("binary"));expect(failure?.message).toContain(sha("tampered"));expect(failure?.message).not.toContain(index);
  rmSync(index);
  const absent=await assertSealedFilesV1(sealed,digest).then(()=>undefined,error=>error as Error);
  expect(absent?.message).toContain(index+" expected "+sha("index")+" actual absent");expect(absent?.message).toContain(binary);
 }finally{rmSync(root,{recursive:true,force:true});}
});


import {Database} from "bun:sqlite";
import fixture from "./🔣️continuation.json" with {type:"json"};
import {CurrentPhysicalOwnerV1} from "../../../../../../../../🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";
import {recheckSealedFilesContinuedV1} from "../🟦️.ts";

/** 🔁️ Each retained verification has finite renewed authority and still detects changed sealed bytes. */
test("sealed rechecks renew bounded physical observation without losing custody",async()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-continuation-")),path=join(root,"witness"),control=()=>({maxWork:fixture.maxWork,maxBytes:fixture.maxBytes,chunkBytes:fixture.chunkBytes,cancelled:()=>false,remainingMs:()=>10000,onProgress:()=>{}});
 try{
  writeFileSync(path,fixture.content);const owner=new CurrentPhysicalOwnerV1(root,control());const measured=await owner.measure(path);expect(measured?.sha256).toBe(sha(fixture.content));
  const oracle=new Database(":memory:");try{
   const equal=oracle.query("select ?1 = ?2 as matches");
   for(let i=0;i<fixture.rechecks;i++){await recheckSealedFilesContinuedV1(root,owner.custody,control,[{path,sha256:sha(fixture.content)}]);expect((equal.get(sha(readFileSync(path,"utf8")),sha(fixture.content)) as {matches:number}).matches).toBe(1);}
   await expect(recheckSealedFilesContinuedV1(root,owner.custody,()=>({...control(),cancelled:()=>true}),[{path,sha256:sha(fixture.content)}])).rejects.toThrow("cancelled");
   await expect(recheckSealedFilesContinuedV1(root,owner.custody,()=>({...control(),maxWork:1}),[{path,sha256:sha(fixture.content)}])).rejects.toThrow();
   writeFileSync(path,fixture.changed);expect((equal.get(sha(readFileSync(path,"utf8")),sha(fixture.content)) as {matches:number}).matches).toBe(0);await expect(recheckSealedFilesContinuedV1(root,owner.custody,control,[{path,sha256:sha(fixture.content)}])).rejects.toThrow();
  }finally{oracle.close();}
 }finally{rmSync(root,{recursive:true,force:true});}
});


/** 🗃️ A real-size sealed compiler inventory stays within finite per-file observation authority. */
test("sealed recheck admits the full descriptor compiler roster",async()=>{
 const root=mkdtempSync(join(tmpdir(),"sealed-roster-")),control=()=>({maxWork:fixture.largeMaxWork,maxBytes:16777216,chunkBytes:1024,cancelled:()=>false,remainingMs:()=>60000,onProgress:()=>{}}),owner=new CurrentPhysicalOwnerV1(root,control()),files:{path:string;sha256:string}[]=[];
 try{
  for(let i=0;i<fixture.largeFileCount;i++){const path=join(root,String(i));writeFileSync(path,fixture.content);await owner.measure(path);files.push({path,sha256:sha(fixture.content)});}
  await recheckSealedFilesContinuedV1(root,owner.custody,control,files);
  expect(files.length).toBe(fixture.largeFileCount);
 }finally{rmSync(root,{recursive:true,force:true});}
},60000);
