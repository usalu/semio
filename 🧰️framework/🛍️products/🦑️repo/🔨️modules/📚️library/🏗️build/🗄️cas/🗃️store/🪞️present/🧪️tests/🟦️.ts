import {afterAll,expect,spyOn,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import * as fs from "node:fs/promises";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readdirSync,readFileSync,rmSync,statSync,truncateSync,unlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createCasStoreV1} from "../../🟦️.ts";
import {createCasGuardV1} from "../../../🚦️guard/🟦️.ts";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {collectCasV1} from "../../../🧹️collector/🟦️.ts";
import {reclaimCasObjectsV1} from "../../../🪦️reclaim/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[],directory=():string=>{const base=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();mkdirSync(base,{recursive:true});const path=mkdtempSync(join(base,"cas-present-"));scratch.push(path);return path;};
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const content=new Uint8Array(300000).map((_,index)=>(index*31+(index>>8))%251),other=content.map(byte=>byte^1),hash=createHash("sha256").update(content).digest("hex");
const store=(root:string)=>createCasStoreV1({root,guard:createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0})});
const left=(root:string):string[]=>existsSync(join(root,"v1","t"))?readdirSync(join(root,"v1","t")):[];
async function* pieces(bytes:Uint8Array,at?:(offset:number)=>void):AsyncGenerator<Uint8Array>{for(let offset=0;offset<bytes.length;offset+=65536){at?.(offset);yield bytes.subarray(offset,offset+65536);}}
async function writes<T>(work:()=>Promise<T>):Promise<Readonly<{value:T;opened:number}>>{
 const real=fs.open;let opened=0;const spy=spyOn(fs,"open").mockImplementation((async(path:string,flags?:string,mode?:number)=>{if(flags==="wx"&&/[\\/]t[\\/]/u.test(path))opened++;return real(path,flags,mode);}) as unknown as typeof fs.open);
 try{return{value:await work(),opened};}finally{spy.mockRestore();}
}

test("an offered object that lies here whole is checked and not written, as an independent model says",async()=>{
 const run=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{input:JSON.stringify(vectors),encoding:"utf8"});expect(run.stderr).toBe("");
 const model=JSON.parse(run.stdout) as {id:string;outcome:string;written:boolean}[],seen:typeof model=[];
 for(const row of vectors.cases){
  const root=directory(),cas=store(root),path=cas.objectPath(hash);
  if(row.held!=="none")await cas.put(content);
  if(row.held==="cut"){chmodSync(path,0o644);truncateSync(path,1000);chmodSync(path,0o444);}
  const source=pieces(row.offered==="other"?other:row.offered==="short"?content.subarray(0,1000):content,offset=>{if(row.offered==="broken"&&offset>0)throw Error("the sender is gone");});
  const {value,opened}=await writes(()=>cas.putChecked(source,{...row.names.includes("hash")?{hash}:{},...row.names.includes("size")?{size:content.length}:{}}));
  seen.push({id:row.id,outcome:value.outcome,written:opened>0});
  expect([row.id,left(root)]).toEqual([row.id,[]]);
  if(value.outcome==="exists"||value.outcome==="created"||row.held==="whole")expect([row.id,Buffer.compare(readFileSync(path),content),statSync(path).nlink]).toEqual([row.id,0,1]);
 }
 expect(seen).toEqual(model);expect(seen).toEqual(vectors.cases.map(({id,outcome,written})=>({id,outcome,written})));
},60000);

test("an object that leaves the store while it is offered takes its place again",async()=>{
 const root=directory(),cas=store(root);await cas.put(content);const path=cas.objectPath(hash);
 const {value,opened}=await writes(()=>cas.putChecked(pieces(content,offset=>{if(offset===65536)unlinkSync(path);}),{hash,size:content.length}));
 expect([value.outcome,opened]).toEqual(["created",0]);expect(Buffer.compare(readFileSync(path),content)).toBe(0);expect(left(root)).toEqual([]);
});

test("a refused admission leaves no link behind, and a held object asks for no room",async()=>{
 const root=directory(),plain=store(root);await plain.put(content);const asked:number[]=[];
 const guard={...createCasGuardV1({root,policy:CAS_POLICY_V1,partition:()=>undefined,usage:async()=>0}),admit:async(bytes:number)=>{asked.push(bytes);throw Error("full");}} as ReturnType<typeof createCasGuardV1>;
 await expect(createCasStoreV1({root,guard}).putChecked(pieces(content),{hash,size:content.length})).rejects.toThrow("full");
 expect(asked).toEqual([0]);expect(left(root)).toEqual([]);expect(statSync(plain.objectPath(hash)).nlink).toBe(1);
});

const later=()=>Date.now()+10*CAS_POLICY_V1.minAgeMs+60000;
test("a clean-up that runs between the check and the answer never leaves the store without the object",async()=>{
 const calls:readonly (readonly [string,(root:string,cas:ReturnType<typeof store>)=>Promise<unknown>])[]=[
  ["reclaim by digest",(_,cas)=>reclaimCasObjectsV1(cas,[hash],{now:later})],
  ["a whole collection with no room",root=>collectCasV1({root,policy:{...CAS_POLICY_V1,capBytes:1,minimumCapBytes:1},role:"test",areas:[],now:later})],
 ];
 for(const [name,clean] of calls){
  const control=directory(),held=store(control);await held.put(content);await clean(control,held);expect([name,"leaves without an upload",existsSync(held.objectPath(hash))]).toEqual([name,"leaves without an upload",false]);
  const root=directory(),cas=store(root);await cas.put(content);let ran=0;
  async function* source():AsyncGenerator<Uint8Array>{for(let offset=0;offset<content.length;offset+=65536){yield content.subarray(offset,offset+65536);if(offset===65536){await clean(root,cas);ran++;}}}
  const answer=await cas.putChecked(source(),{hash,size:content.length});
  expect([name,ran,answer.digest?.hash,Buffer.compare(readFileSync(cas.objectPath(hash)),content),left(root)]).toEqual([name,1,hash,0,[]]);
 }
},60000);

test("uploads of one object at the same time all succeed and leave one whole object, held before or not",async()=>{
 for(const before of [false,true]){
  const root=directory(),cas=store(root);if(before)await cas.put(content);
  async function* slow(index:number):AsyncGenerator<Uint8Array>{for(let offset=0;offset<content.length;offset+=65536){await Bun.sleep((index*7+offset/65536*3)%11);yield content.subarray(offset,offset+65536);}}
  const answers=await Promise.all(Array.from({length:8},(_,index)=>cas.putChecked(slow(index),{hash,size:content.length})));
  expect(answers.every(answer=>answer.digest?.hash===hash)).toBe(true);
  expect([before,Buffer.compare(readFileSync(cas.objectPath(hash)),content),statSync(cas.objectPath(hash)).nlink,left(root)]).toEqual([before,0,1,[]]);
 }
},60000);
