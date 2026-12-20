/** 🫥️ Contract: while the service is idle between collections nothing keeps the store directory busy. The store keeps no handle, and a collection takes `gc.lock` for itself only (open, collect, close, remove): after a put, a read and a full collection nobody holds a file below the root and no lock is left, and while a collection has opened its lock that lock is there and it is gone when the collection ends. */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {CAS_POLICY_V1} from "../../../🧬️schema/🟦️.ts";
import {collectCasV1} from "../../../🧹️collector/🟦️.ts";
import {createCasStoreV1} from "../../../🗃️store/🟦️.ts";

const scratch:string[]=[];
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const holders=(root:string):string=>spawnSync("lsof",["-n","-P","-w","+D",root],{encoding:"utf8"}).stdout.split("\n").slice(1).filter(Boolean).join("\n");
const everything={policy:CAS_POLICY_V1,unreferencedOnly:true,unreferencedStepBytes:Number.POSITIVE_INFINITY,areas:[]};

test.skipIf(!Bun.which("lsof"))("after a put, a read and a collection nobody holds the store directory and no lock is left",async()=>{
 const base=mkdtempSync(join(tmpdir(),"cas-idle-"));scratch.push(base);
 const root=join(base,"cas");mkdirSync(root,{recursive:true});
 const store=createCasStoreV1({root,policy:{...CAS_POLICY_V1,touchGranularityMs:0}});
 const digest=await store.put(Buffer.from("idle object"));
 expect(Buffer.from((await store.read(digest.hash))!).toString()).toBe("idle object");
 expect(await collectCasV1({root,...everything})).toBeDefined();
 expect(existsSync(join(root,"v1","gc.lock"))).toBe(false);
 expect(holders(root)).toBe("");
},120000);

test("a collection that has opened its lock holds it until it has finished",async()=>{
 const base=mkdtempSync(join(tmpdir(),"cas-idle-"));scratch.push(base);
 const root=join(base,"cas");mkdirSync(root,{recursive:true});
 let opened!:()=>void,allow!:()=>void;const seen=new Promise<void>(done=>{opened=done;}),gate=new Promise<void>(done=>{allow=done;});
 const running=collectCasV1({root,...everything,requireLock:true,openLock:async path=>{const {open}=await import("node:fs/promises");const handle=await open(path,"wx");opened();await gate;return handle;}});
 await seen;
 expect(existsSync(join(root,"v1","gc.lock"))).toBe(true);
 allow();await running;
 expect(existsSync(join(root,"v1","gc.lock"))).toBe(false);
},120000);
