import {test,expect} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import rows from "./memo-trust-cases.json";
import schema from "./memo-trust-schema.json";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,writeFileSync,lstatSync,rmSync} from "node:fs";
import {join,resolve} from "node:path";
import {CurrentPhysicalOwnerV1,CurrentPhysicalFilesV1} from "../../../../../../../🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📁️current/🟦️.ts";

test("unsealed persisted memo cannot replace actual first observed digest",async()=>{const sink=resolve(import.meta.dir,"🗑️generated");mkdirSync(sink,{recursive:true});const root=mkdtempSync(join(sink,"memo-proof-")),build=join(root,"build"),file=join(root,"input"),memo=join(build,"semio-digest-memo");try{mkdirSync(memo,{recursive:true});writeFileSync(file,"actual bytes");const stat=lstatSync(file,{bigint:true}),identity=[stat.dev,stat.ino,stat.size,stat.mtimeNs,stat.ctimeNs].map(String),forged="0".repeat(64),actual=createHash("sha256").update("actual bytes").digest("hex");writeFileSync(join(memo,"digests.json"),JSON.stringify({version:1,entries:[[file,identity,forged,Number(stat.size)]]}));const custody=new CurrentPhysicalFilesV1(),owner=new CurrentPhysicalOwnerV1(root,{maxBytes:10000,maxWork:100,chunkBytes:1024,cancelled:()=>false,remainingMs:()=>10000,onProgress:()=>{}},custody);expect(await owner.digest(file)).toBe(actual);expect(forged).not.toBe(actual);expect(custody.observedReads().bytes).toBe(12);}finally{rmSync(root,{recursive:true,force:true});}});


test("same custody deduplicates reads and final transfer hashes again",async()=>{const sink=resolve(import.meta.dir,"🗑️generated");mkdirSync(sink,{recursive:true});const root=mkdtempSync(join(sink,"memo-phase-")),file=join(root,"input"),body="actual bytes";try{writeFileSync(file,body);const control={maxBytes:10000,maxWork:100,chunkBytes:1024,cancelled:()=>false,remainingMs:()=>10000,onProgress:()=>{}},custody=new CurrentPhysicalFilesV1(),owner=new CurrentPhysicalOwnerV1(root,control,custody),valid=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");try{for(const row of rows){expect(valid(row)).toBe(true);expect(db.query("SELECT CASE WHEN ? = 'final' THEN 2 ELSE 1 END AS n").get(row.phase)).toEqual({n:row.expectedReads});if(row.phase==="final")await owner.recheck();else await owner.digest(file);expect(custody.observedReads().bytes).toBe(row.expectedReads*body.length);}writeFileSync(file,"other bytes!");await expect(owner.recheck()).rejects.toThrow("changed before transfer");}finally{db.close();}}finally{rmSync(root,{recursive:true,force:true});}});
