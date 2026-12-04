/** 🧊️ Contract: after a session sealed its inputs, a concurrent rewrite of a shared-lane input never fails the post-build recheck, while a rewrite of a claim still held live does; an independent Python sha256 validates the claimed digests. */
import {afterAll,beforeAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,rmdirSync,statSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,sep} from "node:path";
import {CurrentPhysicalFilesV1,CurrentPhysicalOwnerV1} from "../../🟦️.ts";
import type {FileObservationControlV1} from "../../../🟦️.ts";
import {testPythonV1} from "../../../../../🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import vector from "./progress.json";

const control=():FileObservationControlV1=>({maxBytes:64*1024*1024,maxWork:1_000_000,chunkBytes:4096,cancelled:()=>false,remainingMs:()=>60_000,onProgress:()=>undefined});
const python=testPythonV1();
let root:string;
beforeAll(()=>{root=realpathSync(mkdtempSync(join(tmpdir(),"sealed-subset-")));});
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("recheck reports verified files and bytes against an independent fixture",async()=>{
 const files=new CurrentPhysicalFilesV1(),owner=new CurrentPhysicalOwnerV1(root,control(),files),rows: Parameters<FileObservationControlV1["onProgress"]>[0][]=[];
 for(const [index,content] of vector.files.entries()){const path=join(root,`progress-${index}`);writeFileSync(path,content);await owner.read(path);}
 const reference=Bun.spawnSync([python!,"-I","-c","import json,sys; v=json.loads(sys.argv[1]); print(len(v),sum(len(s.encode()) for s in v))",JSON.stringify(vector.files)]);
 expect(reference.exitCode).toBe(0);expect(reference.stdout.toString().trim()).toBe(`${vector.totalFiles} ${vector.totalBytes}`);
 await files.recheck(()=>({...control(),onProgress:row=>rows.push(row)}));
 expect(rows[0]).toEqual({phase:"recheck",work:0,totalWork:vector.totalFiles,bytes:0,totalBytes:vector.totalBytes});
 expect(rows.at(-1)).toEqual({phase:"recheck",work:vector.totalFiles,totalWork:vector.totalFiles,bytes:vector.totalBytes,totalBytes:vector.totalBytes});
 expect(rows.every((row,index)=>row.phase==="recheck"&&row.totalWork===vector.totalFiles&&row.totalBytes===vector.totalBytes&&(!index||row.work>=rows[index-1]!.work&&row.bytes>=rows[index-1]!.bytes))).toBe(true);
 const path=join(root,"progress-0");writeFileSync(path,"changed");rows.length=0;
 await expect(files.recheck(()=>({...control(),onProgress:row=>rows.push(row)}))).rejects.toThrow("before transfer");
 expect(rows.every(row=>row.work<vector.totalFiles)).toBe(true);
 rows.length=0;await files.subset(new Set()).recheck(()=>({...control(),onProgress:row=>rows.push(row)}));
 expect(rows).toEqual([{phase:"recheck",work:0,totalWork:0,bytes:0,totalBytes:0}]);
});

test("the owning recheck counts cumulative progress once and still enforces the total budget",async()=>{
 const row=vector.ownerBudget,reference=Bun.spawnSync([python!,"-I","-c","import json,sys; print(2*sum(json.loads(sys.argv[1])))",JSON.stringify(row.fileBytes)]);
 expect(reference.exitCode).toBe(0);
 const total=Number(reference.stdout.toString().trim());
 expect(row.admittedBytes).toBeGreaterThan(total);
 expect(row.refusedBytes).toBeLessThan(total);
 const exercise=async(maxBytes:number)=>{
  const directory=join(root,"owner-"+maxBytes);mkdirSync(directory);
  const owner=new CurrentPhysicalOwnerV1(directory,{...control(),maxBytes});
  for(const [index,bytes] of row.fileBytes.entries()){
   const path=join(directory,"file-"+index);
   writeFileSync(path,"x".repeat(bytes));
   await owner.digest(path);
  }
  await owner.recheck();
  return owner.observedReads().bytes;
 };
 await expect(exercise(row.admittedBytes)).resolves.toBe(total);
 await expect(exercise(row.refusedBytes)).rejects.toThrow("Current observation budget");
});

test("a rewritten sealed input is outside the subset recheck, a rewritten live claim is refused",async()=>{
 const input=join(root,"input.rlib"),output=join(root,"output.rlib");writeFileSync(input,"input-v1");writeFileSync(output,"output-v1");
 const files=new CurrentPhysicalFilesV1(),owner=new CurrentPhysicalOwnerV1(root,control(),files);
 await owner.read(input);await owner.read(output);
 const oracle=Bun.spawnSync([python!,"-I","-c","import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())",input]).stdout.toString().trim();
 expect(files.claims.get(input)!.sha256).toBe(oracle);
 writeFileSync(input,"input-v2-by-a-peer-lane");writeFileSync(output,"output-v2-by-a-peer-lane");
 await expect(files.recheck(control)).rejects.toThrow("before transfer");
 await files.subset(new Set()).recheck(control);
 await expect(files.subset(new Set([output])).recheck(control)).rejects.toThrow("before transfer");
 expect([...files.subset(new Set([input])).claims.keys()]).toEqual([input]);
});

test("the provenance session rechecks sealed inputs only at close, never again for a completed view",async()=>{
 const source=await Bun.file(join(import.meta.dir,"../../../../../🏃️process/📦️artifacts/🏗️native-build/🟦️.ts")).text(),body=source.slice(source.indexOf("private async recheckCompletedFiles"));
 expect(body.slice(0,400)).toContain('const sealed=this.state==="closed"');
 expect(body.slice(0,2000)).toContain("shared.files.subset(");
 expect(body.slice(0,2000)).toContain("this.originalClaims.has(path)");
});

test("a peer adding a file to a sealed input directory passes, to a live output directory fails",async()=>{
 const sealedDirectory=join(root,"sealed","out"),liveDirectory=join(root,"live","out");mkdirSync(sealedDirectory,{recursive:true});mkdirSync(liveDirectory,{recursive:true});
 const input=join(sealedDirectory,"dep.rlib"),output=join(liveDirectory,"deliverable.wasm");writeFileSync(input,"dep");writeFileSync(output,"wasm");
 const owner=new CurrentPhysicalOwnerV1(root,control(),new CurrentPhysicalFilesV1());
 await owner.read(input);await owner.read(output);await owner.digest(sealedDirectory);await owner.digest(liveDirectory);
 const live=(path:string)=>output.startsWith(path+sep);
 await owner.recheckStructure();
 writeFileSync(join(sealedDirectory,"peer.rlib"),"added by a peer lane");
 await expect(owner.recheckStructure()).rejects.toThrow("roster changed");
 await owner.recheckStructure(live);
 writeFileSync(join(liveDirectory,"peer.wasm"),"added by a peer lane");
 await expect(owner.recheckStructure(live)).rejects.toThrow("roster changed");
});

test("the sealed recheck keeps rosters only of directories holding an original output claim",async()=>{
 const source=await Bun.file(join(import.meta.dir,"../../../../../🏃️process/📦️artifacts/🏗️native-build/🟦️.ts")).text(),body=source.slice(source.indexOf("private async recheckCompletedFiles"),source.indexOf("private async recheckCompletedFiles")+2600);
 expect(body).toContain("claimDirectoriesV1(this.originalClaims)");
 expect(body).toContain("shared.structures(path => directories.has(path))");
});

test("a disappeared observed directory is refused before transfer",async()=>{
 const directory=join(root,"disappeared");mkdirSync(directory);
 const owner=new CurrentPhysicalOwnerV1(root,control());
 const oracle=Bun.spawnSync([python!,"-I","-c","import hashlib;print(hashlib.sha256(bytes([91,93])).hexdigest())"]);
 expect(oracle.exitCode).toBe(0);
 expect(await owner.digest(directory)).toBe(oracle.stdout.toString().trim());
 await owner.recheckStructure();
 rmdirSync(directory);
 await expect(owner.recheckStructure()).rejects.toThrow("Current directory changed before transfer");
});

test("shared custody keeps each structural proof bounded across stage and seal",async()=>{
 const {sharedProvenanceCustodyV1}=await import("../../../../../🏃️process/📦️artifacts/🏗️native-build/🟦️.ts"),row=vector.structuralContinuation,directory=join(root,"structural-continuation");mkdirSync(directory);for(let i=0;i<row.files;i++)writeFileSync(join(directory,`file-${i}`),"x");
 const reference=Bun.spawnSync([python!,"-I","-c","import os,sys; print(len(os.listdir(sys.argv[1])))",directory]);expect(reference.exitCode).toBe(0);expect(Number(reference.stdout.toString())).toBe(row.files);
 let cancelled=false,expired=false,short=false;const fresh=()=>({...control(),maxWork:short?1:row.maxWork,maxBytes:row.maxBytes,cancelled:()=>cancelled,remainingMs:()=>expired?0:60000});const custody=sharedProvenanceCustodyV1(root,fresh),invocation=custody.invocation();expect((await invocation.port.directoryEntries(directory))?.length).toBe(row.files);
 for(let pass=0;pass<row.passes;pass++)await invocation.settle();await custody.recheck();short=true;await expect(custody.recheck()).rejects.toThrow("budget");short=false;expired=true;await expect(custody.recheck()).rejects.toThrow("deadline");expired=false;cancelled=true;await expect(custody.recheck()).rejects.toThrow("cancelled");cancelled=false;writeFileSync(join(directory,"new-file"),"changed");await expect(custody.recheck()).rejects.toThrow("roster changed");
});

test("single-port provenance spends a fresh bounded proof for retained file recheck",async()=>{
 const {portProvenanceCustodyV1}=await import("../../../../../🏃️process/📦️artifacts/🏗️native-build/🟦️.ts"),row=vector.singlePortContinuation,path=join(root,"single-port-output");writeFileSync(path,"x".repeat(row.bytes));const second=path+"-2";writeFileSync(second,"z".repeat(row.bytes));
 let cancelled=false,expired=false,short=false;const fresh=()=>({...control(),maxBytes:short?1:row.maxBytes,cancelled:()=>cancelled,remainingMs:()=>expired?0:60000});const owner=new CurrentPhysicalOwnerV1(root,{...fresh(),maxBytes:row.maxBytes*2}),custody=portProvenanceCustodyV1(owner,fresh);
 const digest=await custody.invocation().port.digest(path);expect(await custody.invocation().port.digest(second)).toBeDefined();const pythonDigest=Bun.spawnSync([python!,"-I","-c","import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],\"rb\").read()).hexdigest())",path]);expect(pythonDigest.exitCode).toBe(0);expect(digest).toBe(pythonDigest.stdout.toString().trim());await custody.recheck();
 short=true;await expect(custody.recheck()).rejects.toThrow("Current observation budget");short=false;expired=true;await expect(custody.recheck()).rejects.toThrow("deadline");expired=false;cancelled=true;await expect(custody.recheck()).rejects.toThrow("cancelled");cancelled=false;writeFileSync(path,"y".repeat(row.bytes));await expect(custody.recheck()).rejects.toThrow("changed before transfer");writeFileSync(path,"y".repeat(row.maxBytes+1));await expect(custody.recheck()).rejects.toThrow("byte-capacity");
});

test("memo-hit logical bytes remain bounded by the exact claim roster",async()=>{
 const {portProvenanceCustodyV1}=await import("../../../../../🏃️process/📦️artifacts/🏗️native-build/🟦️.ts"),{DigestMemoV1}=await import("../../🧠️memo/🟦️.ts"),row=vector.singlePortContinuation,memo=new DigestMemoV1(join(root,"memo")),paths=[join(root,"memo-one"),join(root,"memo-two")];
 for(const path of paths){writeFileSync(path,"m".repeat(row.bytes));const hash=Bun.spawnSync([python!,"-I","-c","import hashlib,sys; print(hashlib.sha256(open(sys.argv[1],\"rb\").read()).hexdigest())",path]);expect(hash.exitCode).toBe(0);const stat=statSync(path,{bigint:true});expect(memo.remember(path,[stat.dev,stat.ino,stat.size,stat.mtimeNs,stat.ctimeNs],{sha256:hash.stdout.toString().trim(),byteLength:row.bytes},Date.now()+10000)).toBe(true);}
 const fresh=()=>({...control(),maxBytes:row.maxBytes}),files=new CurrentPhysicalFilesV1(memo),owner=new CurrentPhysicalOwnerV1(root,fresh(),files),custody=portProvenanceCustodyV1(owner,fresh);for(const path of paths)expect(await owner.digest(path)).toBeDefined();expect(files.observedReads().bytes).toBe(0);await custody.recheck();expect(files.observedReads().bytes).toBe(0);
});
