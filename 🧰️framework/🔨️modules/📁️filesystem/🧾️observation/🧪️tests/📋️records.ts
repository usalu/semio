import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdir,mkdtemp,rm,symlink,utimes,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readBoundedRecordV1} from "../🟦️.ts";
import {readBoundedRecordSetV1} from "../📁️current/🟦️.ts";
import {readPhysicalRecordSyncV1} from "../📋️record/🟦️.ts";
import fixture from "./📋️records.json" with {type:"json"};

test("bounded status reads respect exact bytes, freshness, cancellation and record custody",async()=>{
 const root=await mkdtemp(join(tmpdir(),"record-")),target=join(root,"target");
 const validate=new Ajv().compile({type:"object",required:["version","origin"],properties:{version:{const:1},origin:{type:"string",pattern:"^g[0-9]+-m[0-9]+$"}},additionalProperties:false});
 try{
  await writeFile(target,fixture.contents);
  for(const sample of fixture.cases){
   const file=join(root,sample.name);
   if(sample.kind==="file"){await writeFile(file,fixture.contents);await utimes(file,1,1);}
   if(sample.kind==="directory")await mkdir(file);
   if(sample.kind==="symlink"){try{await symlink(target,file);}catch(error){if(process.platform==="win32"&&(error as {code?:string}).code==="EPERM")continue;throw error;}}
   const result=await readBoundedRecordV1(file,sample.maximum,{physical:sample.physical,freshAfter:sample.freshAfter,signal:sample.cancelled?AbortSignal.abort():undefined});
   if(!sample.accept){expect(result,sample.name).toBeUndefined();continue;}
   const decoded=JSON.parse(result!.text);
   expect(validate(decoded),sample.name).toBe(true);
   expect(decoded,sample.name).toEqual(fixture.record);
  }
 }finally{await rm(root,{recursive:true,force:true});}
});

test("an aborted batch keeps the first finished record and ignores late arrivals",async()=>{
 const root=await mkdtemp(join(tmpdir(),"record-batch-")),controller=new AbortController();
 try{
  for(const name of ["a","b","c"]){await mkdir(join(root,name));await writeFile(join(root,name,"status.json"),fixture.contents);}
  const publications:unknown[][]=[];
  const observed=await readBoundedRecordSetV1(root,"status.json",31,value=>value,{
   signal:controller.signal,publish(rows){publications.push([...rows]);controller.abort();},
  });
  expect(observed).toEqual([fixture.record]);
  expect(publications).toEqual([[fixture.record]]);
 }finally{await rm(root,{recursive:true,force:true});}
});

test("the synchronous physical read agrees with the bounded physical read",async()=>{
 const root=await mkdtemp(join(tmpdir(),"record-sync-")),target=join(root,"target");
 try{
  await writeFile(target,fixture.contents);
  for(const sample of fixture.cases){
   const file=join(root,sample.name);
   if(sample.kind==="file")await writeFile(file,fixture.contents);
   if(sample.kind==="directory")await mkdir(file);
   if(sample.kind==="symlink"){try{await symlink(target,file);}catch(error){if(process.platform==="win32"&&(error as {code?:string}).code==="EPERM")continue;throw error;}}
   const expected=await readBoundedRecordV1(file,sample.maximum,{physical:true});
   expect(readPhysicalRecordSyncV1(file,sample.maximum),sample.name).toBe(expected?.text as string);
   expect(expected!==undefined,sample.name).toBe(sample.kind==="file"&&sample.maximum>=fixture.contents.length);
  }
 }finally{await rm(root,{recursive:true,force:true});}
});
