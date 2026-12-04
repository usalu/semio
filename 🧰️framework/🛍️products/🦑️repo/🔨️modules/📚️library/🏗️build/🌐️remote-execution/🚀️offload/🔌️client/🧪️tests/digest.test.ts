import {expect,test} from "bun:test";
import Ajv from "ajv";
import {sha256} from "@noble/hashes/sha2.js";
import {validateJsonSchemaSubset} from "../../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {runBoundedOffloadPhaseV1,readOffloadOutputsV1,writeOffloadOutputsV1,OffloadOutputCustodyErrorV1} from "../🟦️.ts";
import {mkdtempSync,existsSync,rmSync,readFileSync,writeFileSync,renameSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import schema from "./digest.schema.json" with {type:"json"};
import fixtures from "./digest.json" with {type:"json"};
import custody from "./custody.json" with {type:"json"};
import custodySchema from "./custody.schema.json" with {type:"json"};
import {Database} from "bun:sqlite";

test("CAS output bytes match their declared digest and size",async()=>{
 expect(validateJsonSchemaSubset(schema,fixtures,schema as never)).toEqual([]);
 const ajv=new Ajv({strict:false});expect(ajv.validate(schema,fixtures),JSON.stringify(ajv.errors)).toBe(true);
 for(const row of fixtures){
  const independent=row.bytes!==null&&Buffer.byteLength(row.bytes)===row.size&&Buffer.from(sha256(Buffer.from(row.bytes))).toString("hex")===row.hash;
  expect(independent,row.name).toBe(row.valid);
  const content={read:async()=>row.bytes===null?undefined:Buffer.from(row.bytes)} as never;
  const result={output_directories:[],output_files:[{path:"out/a",digest:{hash:row.hash,size_bytes:row.size}}],stdout_raw:new Uint8Array(),stderr_raw:new Uint8Array(),exit_code:0};
  const reading=readOffloadOutputsV1(content,"main",result,"",["out/a"]);
  if(row.valid)expect(row.bytes,row.name).toBe(Buffer.from((await reading).files.get("out/a")!).toString());
  else await expect(reading,row.name).rejects.toThrow();
 }
});

test("directory, stream and landed file blobs reject missing or altered content",async()=>{
 const digest={hash:fixtures[0]!.hash,size_bytes:3};
 const result={output_directories:[],output_files:[],stdout_raw:new Uint8Array(),stderr_raw:new Uint8Array(),exit_code:0};
 const missing={read:async()=>undefined} as never,corrupt={read:async()=>Buffer.from("abd")} as never;
 await expect(readOffloadOutputsV1(missing,"main",{...result,stdout_digest:digest},"",[])).rejects.toThrow();
 await expect(readOffloadOutputsV1(corrupt,"main",{...result,output_directories:[{path:"out",root_directory_digest:digest}]},"out",[])).rejects.toThrow();
 const empty=await readOffloadOutputsV1(missing,"main",result,"",[]);
 expect(empty.stdout.length).toBe(0);expect(empty.stderr.length).toBe(0);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"output-digest-"));
 try{
  await expect(writeOffloadOutputsV1(corrupt,"main",{...empty,directory:new Map([["a",{digest,executable:false}]])},root,(_name,bytes)=>bytes)).rejects.toThrow();
  expect(existsSync(join(root,"a"))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});


test("remote output writes settle before failed fallback and preserve prior outputs",async()=>{
 const base=await readOffloadOutputsV1({read:async()=>undefined} as never,"main",{output_directories:[],output_files:[],stdout_raw:new Uint8Array(),stderr_raw:new Uint8Array(),exit_code:0},"out",[]);
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"output-custody-"));let release!:()=>void;const blocked=new Promise<void>(done=>{release=done;});let finished=false;
 try{writeFileSync(join(root,"late"),"original");const bytes=Buffer.from("abc"),digest={hash:fixtures[0]!.hash,size_bytes:3};const content={read:async(_instance:string,key:{hash:string})=>key.hash===digest.hash?(await blocked,bytes):undefined} as never;
  const work=writeOffloadOutputsV1(content,"main",{...base,directory:new Map([["bad",{digest:{hash:"f".repeat(64),size_bytes:3},executable:false}],["late",{digest,executable:false}]])},root,(_name,bytes)=>bytes).then(()=>{finished=true;return false;},()=>{finished=true;return true;});
  await new Promise(done=>setTimeout(done,20));const early=finished;release();const rejected=await work;await new Promise(done=>setTimeout(done,20));expect(early).toBe(false);expect(rejected).toBe(true);expect(readFileSync(join(root,"late"),"utf8")).toBe("original");
 }finally{release();rmSync(root,{recursive:true,force:true});}
});


test("remote output custody follows the independent transaction vectors",async()=>{
 expect(new Ajv({strict:true}).validate(custodySchema,custody)).toBe(true);const db=new Database(":memory:");
 try{db.exec("create table outputs(name text primary key, bytes text)");for(const row of custody.cases){
  db.exec("delete from outputs; insert into outputs values ('a','old-a'),('b','old-b'); begin; update outputs set bytes='abc' where name='a'");if(row.fail==='none')db.exec("update outputs set bytes='abc' where name='b'; commit");else db.exec("rollback");const oracle=db.query("select name,bytes from outputs order by name").all() as {name:string;bytes:string}[];
  const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"output-custody-"));const controller=new AbortController();let release!:()=>void;const blocked=new Promise<void>(done=>{release=done;});
  try{writeFileSync(join(root,"a"),"old-a");writeFileSync(join(root,"b"),"old-b");const bytes=Buffer.from("abc"),digest={hash:fixtures[0]!.hash,size_bytes:3};const failDigest={hash:"f".repeat(64),size_bytes:3};let reads=0;
   const content={read:async(_instance:string,key:{hash:string})=>{reads++;if(row.fail==="fetch"&&key.hash===failDigest.hash)return undefined;if(row.fail==="cancel"){await blocked;return bytes;}return bytes;}} as never;
   const base=await readOffloadOutputsV1({read:async()=>undefined} as never,"main",{output_directories:[],output_files:[],stdout_raw:new Uint8Array(),stderr_raw:new Uint8Array(),exit_code:0},"out",[]);
   const ports={rename:(from:string,to:string)=>{if(row.fail==="cancel-promote"&&from===join(root,"a"))controller.abort();if((row.fail==="promote"||row.fail==="rollback")&&from.endsWith("s1"))throw Error("promotion failed");if(row.fail==="rollback"&&from.endsWith("b0"))throw Error("restore failed");renameSync(from,to);}};
   const work=writeOffloadOutputsV1(content,"main",{...base,directory:new Map([["a",{digest,executable:false}],["b",{digest:row.fail==="fetch"?failDigest:digest,executable:false}]])},root,(_name,bytes)=>bytes,controller.signal,ports).then(()=>null,error=>error);
   if(row.fail==="cancel"){await new Promise(done=>setTimeout(done,10));controller.abort();release();}
   const error=await work;expect(error===null,row.name).toBe(row.expected==="committed");expect(error instanceof OffloadOutputCustodyErrorV1,row.name).toBe(row.expected==="terminal");
   if(row.expected!=="terminal"){expect(readFileSync(join(root,"a"),"utf8"),row.name).toBe(oracle[0]!.bytes);expect(readFileSync(join(root,"b"),"utf8"),row.name).toBe(oracle[1]!.bytes);}
  }finally{release();rmSync(root,{recursive:true,force:true});}
 }}finally{db.close();}
});


test("remote output paths cannot escape their destination",async()=>{
 const base=await readOffloadOutputsV1({read:async()=>undefined} as never,"main",{output_directories:[],output_files:[],stdout_raw:new Uint8Array(),stderr_raw:new Uint8Array(),exit_code:0},"out",[]),root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"output-path-")),digest={hash:fixtures[0]!.hash,size_bytes:3};
 try{for(const name of["../outside","a/../outside","/absolute","C:/escape","a\\escape","nul\0name"]){await expect(writeOffloadOutputsV1({read:async()=>Buffer.from("abc")} as never,"main",{...base,directory:new Map([[name,{digest,executable:false}]])},root,(_name,bytes)=>bytes),name).rejects.toThrow();}}finally{rmSync(root,{recursive:true,force:true});}
});


test("announced and required outputs are checked before a pending promotion",async()=>{
 const {missingOutputsV1}=await import("../../../../../⚡️caching/🦀️cargo/🗃️unit-cache/✅️complete/🟦️.ts");const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"output-complete-"));
 try{writeFileSync(join(root,"old"),"original");const input={directory:root,cwd:root,expected:["a","old"],text:JSON.stringify({artifact:join(root,"b"),emit:"link"})};expect(missingOutputsV1({...input,pending:["a"]})).toEqual(["b"]);expect(missingOutputsV1({...input,pending:["a","b"]})).toEqual([]);expect(readFileSync(join(root,"old"),"utf8")).toBe("original");}finally{rmSync(root,{recursive:true,force:true});}
});

test("an already cancelled offload never starts acquiring a resource",async()=>{
 let started=false;
 const controller=new AbortController();
 controller.abort();
 const result=await runBoundedOffloadPhaseV1(async()=>{started=true;},{cancelled:controller.signal,milliseconds:1000});
 expect(result).toEqual({kind:"cancelled"});
 expect(started).toBe(false);
});
