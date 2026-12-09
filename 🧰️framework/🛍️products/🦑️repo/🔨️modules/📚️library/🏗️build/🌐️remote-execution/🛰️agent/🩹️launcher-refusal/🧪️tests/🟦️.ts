import{afterAll,expect,test}from"bun:test";
import{mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{spawnSync}from"node:child_process";
import{launcherRefusalFileV1,readLauncherRefusalV1,writeLauncherRefusalV1}from"../🟦️.ts";

/** 🩹️ Contract: the worker leaves the refusal of its gate work for the readiness loop in one small file; a missing, malformed or old file is no refusal. The independent reader is Python's `json`.
 * @see ../🟦️.ts */
const scratch:string[]=[];afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const temp=():string=>{const path=mkdtempSync(join(tmpdir(),"launcher-refusal-"));scratch.push(path);return path;};
const cases=JSON.parse(readFileSync(join(import.meta.dir,"🔣️.json"),"utf8")) as {write:{message:string;kept:string}[];reads:{file:string|null;nowMs:number;expect:{atMs:number;message:string}|null}[]};

test("a written refusal is read back by the independent Python reader and by ours, long messages keep their end",()=>{
 for(const row of cases.write){
  const root=temp();writeLauncherRefusalV1(root,row.message,1234);
  const python=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),launcherRefusalFileV1(root)],{encoding:"utf8"});
  expect(python.status,python.stderr).toBe(0);
  expect(JSON.parse(python.stdout)).toEqual({atMs:1234,message:row.kept});
  expect(readLauncherRefusalV1(root,1234)).toEqual({atMs:1234,message:row.kept});
 }
});

test("a missing, malformed, foreign or old file is no refusal",()=>{
 for(const row of cases.reads){
  const root=temp();
  if(row.file!==null){writeLauncherRefusalV1(root,"x",0);writeFileSync(launcherRefusalFileV1(root),row.file);}
  expect(readLauncherRefusalV1(root,row.nowMs),JSON.stringify(row)).toEqual(row.expect);
 }
});
