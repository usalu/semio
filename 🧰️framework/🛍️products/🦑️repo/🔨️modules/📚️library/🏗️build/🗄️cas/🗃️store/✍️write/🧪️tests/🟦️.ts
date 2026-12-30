import {afterAll,expect,spyOn,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import * as fs from "node:fs/promises";
import {existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {createCasStoreV1,casObjectPathV1} from "../../🟦️.ts";
import {createCasGuardV1} from "../../../🚦️guard/🟦️.ts";
import {casPackedPathV1} from "../../../🗜️packed/🟦️.ts";
import {packedBytesV1} from "../../../🗜️packed/🧪️tests/🧰️pack.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {RemoteCacheStoreV1} from "../../../../🌐️remote-cache/💾️store/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],directory=(label:string):string=>{const path=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),`cas-write-${label}-`));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const sha=(bytes:Uint8Array):string=>createHash("sha256").update(bytes).digest("hex");
const content=(length:number):Uint8Array=>Uint8Array.from({length},(_,index)=>(index*31+(index>>8))%251);
const writer=async():Promise<typeof import("../🟦️.ts")>=>import("../🟦️.ts");
const narrow=(accepts:readonly number[],bytes:number[]=[],calls:[number,number][]=[],claims=false)=>({write:async(chunk:Uint8Array,offset:number,length:number)=>{const accepted=accepts[calls.length%accepts.length]!,count=Math.min(length,accepted);calls.push([offset,length]);if(count>0)bytes.push(...chunk.subarray(offset,offset+count));return{bytesWritten:claims?accepted:count};}});
const store=(root:string)=>createCasStoreV1({root,guard:createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0})});
const files=(path:string):string[]=>existsSync(path)?readdirSync(path,{recursive:true,withFileTypes:true}).filter(entry=>entry.isFile()).map(entry=>join(entry.parentPath,entry.name)):[];

type FaultV1=(write:(length:number)=>Promise<number>,length:number)=>Promise<number>;
async function faulty<T>(fault:FaultV1,work:()=>Promise<T>):Promise<T>{
 const real=fs.open,spy=spyOn(fs,"open").mockImplementation((async(path:string,flags?:string,mode?:number)=>{
  const handle=await real(path,flags,mode);if(flags!=="wx"||!/[\\/](t|\.tmp)[\\/]/u.test(path))return handle;
  return{close:()=>handle.close(),write:async(chunk:Uint8Array,offset=0,length=chunk.byteLength-offset)=>({bytesWritten:await fault(async count=>count>0?(await handle.write(chunk,offset,count)).bytesWritten:0,length),buffer:chunk})};
 }) as unknown as typeof fs.open);
 try{return await work();}finally{spy.mockRestore();}
}
const short:FaultV1=(write,length)=>write(Math.min(length,7000));
const stuck:FaultV1=async()=>0;
const lying:FaultV1=async(write,length)=>{await write(length-1);return length;};

test("short writes hand on every byte in order, as an independent writer does",async()=>{
 const {writeCasChunkV1}=await writer(),run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(vectors.cases),encoding:"utf8"});
 expect(run.stderr).toBe("");const oracle=JSON.parse(run.stdout) as {bytes:number[];sha256:string}[];
 for(const[index,row]of vectors.cases.entries()){
  const bytes:number[]=[],calls:[number,number][]=[];
  await writeCasChunkV1(narrow(row.accepts,bytes,calls),Uint8Array.from(row.bytes));
  expect([row.id,calls]).toEqual([row.id,row.calls as [number,number][]]);
  expect([row.id,bytes,sha(Uint8Array.from(bytes))]).toEqual([row.id,oracle[index]!.bytes,oracle[index]!.sha256]);
 }
});

test("a write without progress throws instead of turning forever",async()=>{
 const {writeCasChunkV1}=await writer();
 for(const row of vectors.stuck){
  const calls:[number,number][]=[];
  await expect(writeCasChunkV1(narrow(row.accepts,[],calls,true),Uint8Array.from(row.bytes))).rejects.toThrow("cas.write-made-no-progress");
  expect([row.id,calls.length]).toEqual([row.id,row.calls]);
 }
});

test("an abort stops between two writes of one chunk",async()=>{
 const {writeCasChunkV1}=await writer(),abort=new AbortController(),calls:number[]=[];
 await expect(writeCasChunkV1({write:async()=>{calls.push(1);abort.abort();return{bytesWritten:1};}},content(10),abort.signal)).rejects.toThrow();
 expect(calls.length).toBe(1);
});

test("a put whose writes are accepted in part stores the whole content",async()=>{
 const root=directory("short"),bytes=content(100000),digest=await faulty(short,()=>store(root).put(bytes));
 expect(digest).toEqual({hash:sha(bytes),size:bytes.length});
 expect(sha(readFileSync(casObjectPathV1(root,digest.hash)))).toBe(digest.hash);
});

test("a put whose write makes no progress fails and leaves no file",async()=>{
 const root=directory("stuck"),bytes=content(100000);
 await expect(faulty(stuck,()=>store(root).put(bytes))).rejects.toThrow();
 expect(files(join(root,"v1","o"))).toEqual([]);expect(files(join(root,"v1","t"))).toEqual([]);
});

test("a put aborted in the middle of a chunk leaves no file",async()=>{
 const root=directory("abort"),bytes=content(100000),abort=new AbortController();
 await expect(faulty(async(write,length)=>{abort.abort();return write(Math.min(length,7000));},()=>store(root).put(bytes,abort.signal))).rejects.toThrow();
 expect(files(join(root,"v1","o"))).toEqual([]);expect(files(join(root,"v1","t"))).toEqual([]);
});

test("a file that is shorter than what was counted takes no place in the store",async()=>{
 const root=directory("lying"),bytes=content(100000);
 await expect(faulty(lying,()=>store(root).put(bytes))).rejects.toThrow("cas.written-file-has-another-size");
 expect(files(join(root,"v1","o"))).toEqual([]);expect(files(join(root,"v1","t"))).toEqual([]);
});

const packedObject=(root:string,bytes:Uint8Array):string=>{const hash=sha(bytes),target=casPackedPathV1(casObjectPathV1(root,hash));mkdirSync(dirname(target),{recursive:true});writeFileSync(target,packedBytesV1(bytes));return hash;};

test("unpacking with writes accepted in part yields the whole object",async()=>{
 const root=directory("unpack"),bytes=new Uint8Array(400000).fill(7),hash=packedObject(root,bytes);
 const found=await faulty(short,()=>store(root).get(hash));
 expect(found?.size).toBe(bytes.length);expect(statSync(found!.path).size).toBe(bytes.length);expect(sha(readFileSync(found!.path))).toBe(hash);
});

test("unpacking into a shorter file keeps the packed object and publishes nothing",async()=>{
 const root=directory("unpack-lying"),bytes=new Uint8Array(400000).fill(7),hash=packedObject(root,bytes);
 await expect(faulty(lying,()=>store(root).get(hash))).rejects.toThrow("cas.written-file-has-another-size");
 expect(existsSync(casObjectPathV1(root,hash))).toBe(false);expect(existsSync(casPackedPathV1(casObjectPathV1(root,hash)))).toBe(true);expect(files(join(root,"v1","t"))).toEqual([]);
});

test("the cache store writes every byte of a value it keeps itself",async()=>{
 const root=directory("remote"),bytes=content(100000),key=sha(bytes),cache=await RemoteCacheStoreV1.open({identity:"writes",directory:root,maximumBytes:2**30,maximumEntryBytes:2**22,maximumAgeMilliseconds:0,startupScan:"await"});
 try{
  const body=async function*(){yield bytes;};
  await expect(faulty(stuck,()=>cache.put("main","nx",key,body(),{mode:"replace",verify:true}))).rejects.toThrow("cas.write-made-no-progress");
  await expect(faulty(lying,()=>cache.put("main","nx",key,body(),{mode:"replace",verify:true}))).rejects.toThrow("cas.written-file-has-another-size");
  expect(await cache.has("main","nx",key)).toBe(false);
  expect(await faulty(short,()=>cache.put("main","nx",key,body(),{mode:"replace",verify:true}))).toBe("created");
  expect(files(root).filter(path=>path.endsWith(key)).map(path=>sha(readFileSync(path)))).toEqual([key]);
 }finally{await cache.close();}
});
