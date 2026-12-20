import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {spawnSync} from "node:child_process";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createPressureCheckpointsV2,pressureCheckpointV2} from "../🟦️.ts";
import {isHostWardenV1} from "../../🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schedule from "./🔣️schedule.json" with {type:"json"};

test("bounded checkpoint matches independent ordering and the warden schema",()=>{
 const input=fixture.input as Parameters<typeof pressureCheckpointV2>[0],row=pressureCheckpointV2(input,fixture.code);
 const py=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json")],{encoding:"utf8"});expect(py.status).toBe(0);
 const oracle=JSON.parse(py.stdout);
 expect(row.subjects.map(x=>x.pid)).toEqual(oracle.subjects.slice(0,row.subjects.length));
 expect(row.grants.map(x=>x.pid)).toEqual(oracle.grants.slice(0,row.grants.length));
 expect(row.subjects.length+row.omittedSubjects).toBe(input.subjects.length);
 expect(row.grants.length+row.omittedGrants).toBe(input.grants.length);
 expect(isHostWardenV1("PressureCheckpoint",row)).toBe(true);expect(Buffer.byteLength(JSON.stringify(row))).toBeLessThanOrEqual(4096);
});

test("pressure transitions follow the shared SQLite schedule",async()=>{
 const oracle=join(import.meta.dir,"🐍️schedule.py"),schema=join(import.meta.dir,"../../🧬️schema/🔣️.json");
 const checked=spawnSync("python3",["-I",oracle,join(import.meta.dir,"🔣️schedule.json"),schema],{encoding:"utf8"});expect(checked.status,checked.stderr).toBe(0);
 const writes:{path:string;record:unknown}[]=[],write=createPressureCheckpointsV2("/checkpoint",fixture.code,async(path,text)=>{writes.push({path,record:JSON.parse(text)});});
 const input=fixture.input as Parameters<typeof pressureCheckpointV2>[0];
 for(const row of schedule.samples){const before=writes.length;await write({...input,atMs:90000+row.offset,decision:{...input.decision,level:row.level as "calm"|"guard"|"danger",trigger:row.trigger as typeof input.decision.trigger}});expect(writes.length-before).toBe(row.record);}
 for(const row of writes)expect(isHostWardenV1("PressureCheckpoint",row.record)).toBe(true);
});

test("a stalled failed write coalesces pending levels and later writes recover",async()=>{
 const input=fixture.input as Parameters<typeof pressureCheckpointV2>[0],records:any[]=[];
 let rejectFirst!:(error:Error)=>void,entered!:()=>void;
 const started=new Promise<void>(resolve=>{entered=resolve;}),blocked=new Promise<void>((_resolve,reject)=>{rejectFirst=reject;});
 const write=createPressureCheckpointsV2("/checkpoint",fixture.code,async(_path,text)=>{records.push(JSON.parse(text));if(records.length===1){entered();await blocked;}});
 const first=write(input),firstResult=first.then(()=>undefined,error=>error);await started;
 const second=write({...input,atMs:input.atMs+1,decision:{...input.decision,trigger:"swap"}});
 const replacement=write({...input,atMs:input.atMs+2,decision:{...input.decision,trigger:"critical"}});
 const third=write({...input,atMs:input.atMs+3,decision:{...input.decision,level:"danger",trigger:"critical"}});
 await replacement;expect(records).toHaveLength(1);
 rejectFirst(new Error("fixture write refused"));expect((await firstResult).message).toBe("fixture write refused");await Promise.all([second,third]);
 expect(records.map(row=>[row.level,row.trigger])).toEqual([["guard",input.decision.trigger],["guard","critical"],["danger","critical"]]);
 expect(records.every(row=>isHostWardenV1("PressureCheckpoint",row))).toBe(true);
});

test("replacing a pending level preserves the order of its latest observation",async()=>{
 const input=fixture.input as Parameters<typeof pressureCheckpointV2>[0],levels:string[]=[];
 let release!:()=>void,entered!:()=>void;const blocked=new Promise<void>(resolve=>{release=resolve;}),started=new Promise<void>(resolve=>{entered=resolve;});
 const write=createPressureCheckpointsV2("/checkpoint",fixture.code,async(_path,text)=>{levels.push(JSON.parse(text).level);if(levels.length===1){entered();await blocked;}});
 const first=write({...input,decision:{...input.decision,level:"danger",trigger:"critical"}});await started;
 const guard=write({...input,atMs:input.atMs+1});
 const calm=write({...input,atMs:input.atMs+2,decision:{...input.decision,level:"calm",trigger:null,hold:false}});
 await write({...input,atMs:input.atMs+3});release();await Promise.all([first,guard,calm]);
 expect(levels).toEqual(["danger","calm","guard"]);
});

test("concurrent writes are serialized, bounded by bucket and level, and failures are observable",async()=>{
 const dir=mkdtempSync(join(process.env.SEMIO_WARDEN_TEST_DIRECTORY??tmpdir(),"warden-checkpoint-"));
 try{
  const input=fixture.input as Parameters<typeof pressureCheckpointV2>[0],write=createPressureCheckpointsV2(dir,fixture.code);
  await Promise.all([write(input),write({...input,atMs:60001}),write({...input,atMs:90001,decision:{...input.decision,level:"danger"}})]);
  expect(readdirSync(dir).filter(x=>x.endsWith(".json"))).toHaveLength(3);
  for(const name of readdirSync(dir))expect(isHostWardenV1("PressureCheckpoint",JSON.parse(readFileSync(join(dir,name),"utf8")))).toBe(true);
  const bad=join(dir,"file");writeFileSync(bad,"x");const broken=createPressureCheckpointsV2(bad,fixture.code);await expect(broken(input)).rejects.toThrow();rmSync(bad);mkdirSync(bad);await broken(input);expect(readdirSync(bad)).toHaveLength(1);
  const ring=join(dir,"ring"),rotate=createPressureCheckpointsV2(ring,fixture.code);for(let n=0;n<70;n++)await rotate({...input,atMs:30001+n*30000});expect(readdirSync(ring)).toHaveLength(21);
 }finally{rmSync(dir,{recursive:true,force:true});}
});
