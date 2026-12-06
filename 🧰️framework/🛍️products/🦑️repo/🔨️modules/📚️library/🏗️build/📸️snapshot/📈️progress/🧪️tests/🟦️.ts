import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {readyStalledV1} from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🌲️process-tree/🟦️.ts";
import {createSnapshotProgressV1,observeSnapshotProgressV1,snapshotProgressProtocolV1} from "../🟦️.ts";
import {readSnapshotPolicyV1,snapshotCaptureV1} from "../../🟦️.ts";
import inventory from "../../📋️inventory/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

test("only increasing owned source completion extends the actual watchdog window",()=>{
 let completed=0,workAt=0;
 expect(fixture.clock.map(row=>{
  const next=observeSnapshotProgressV1(row.records.map(record=>snapshotProgressProtocolV1.prefix+record),completed);
  if(next>completed)workAt=row.ms;
  completed=next;
  expect(completed).toBe(row.completed);
  return readyStalledV1(row.ms-workAt);
 })).toEqual(fixture.stall);
});

test("physical native and retained source captures publish work and share the independent digest",async()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR,candidate=process.env.SEMIO_TEST_SNAPSHOT_WORKER;
 const oracle=Bun.which("python3")??Bun.which("python");
 if(!artifacts||!candidate||!oracle)throw Error("Snapshot progress test requires an owned artifact directory, native worker and registered Python");
 const directory=mkdtempSync(join(artifacts,"snapshot-progress-")),root=join(directory,"r"),variable=inventory.definitions.Protocol.const.environment,previous=process.env[variable];
 const limits={...readSnapshotPolicyV1(),roots:["src"],rootInputs:[],rustRoots:[]};
 const observed=(root:string)=>Bun.spawnSync([oracle,"-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),root]);
 try{
  mkdirSync(join(root,"src"),{recursive:true});
  for(let n=0;n<fixture.sourceFiles;n++)writeFileSync(join(root,"src",`${n}.txt`),`${n}\n`);
  const independent=observed(root);
  expect(independent.exitCode,independent.stderr.toString()).toBe(0);
  const reference=JSON.parse(independent.stdout.toString());
  expect(reference.stall).toEqual(fixture.stall);
  const capture=async(lane:string)=>{
   let completed=0,first=0;
   const progress=createSnapshotProgressV1(line=>{completed=observeSnapshotProgressV1([line],completed);first||=completed;});
   const base=join(directory,lane);mkdirSync(base);
   const receipt=await snapshotCaptureV1({root,lane},{base,heavyMembers:[],sleep:async()=>{},link:async()=>{},progress},limits);
   expect(receipt.consistent).toBe(true);expect(receipt.files).toBe(fixture.sourceFiles);
   expect(receipt.digest).toBe(reference.digest);expect(first).toBeGreaterThanOrEqual(128);
  };
  delete process.env[variable];
  await capture("retained");
  process.env[variable]=candidate;
  await capture("native");
  const stopped=new AbortController(),cancel=join(directory,"cancel");let turns=0;
  mkdirSync(cancel);
  await expect(snapshotCaptureV1({root,lane:"cancel"},{base:cancel,heavyMembers:[],link:async()=>{},signal:stopped.signal,progress:()=>{turns++;stopped.abort(Error("cancel after real work"));}},limits)).rejects.toThrow("cancel after real work");
  expect(turns).toBe(1);
 }finally{
  if(previous===undefined)delete process.env[variable];else process.env[variable]=previous;
  rmSync(directory,{recursive:true,force:true});
 }
});

test("the source progress publisher needs completed work and never emits a timer beat",()=>{
 let at=0;
 const emitted:number[]=[];
 const progress=createSnapshotProgressV1(line=>emitted.push(observeSnapshotProgressV1([line],0)),()=>at);
 for(const row of fixture.publication){at=row.ms;progress(row.settled);expect(emitted).toEqual(row.emitted);}
});
