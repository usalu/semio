import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import warden from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json" with {type:"json"};
import {readFleetMemoryV1} from "../../📥️readers/🟦️.ts";

const worker=process.env.SEMIO_TEST_FLEET_MEMORY_WORKER;
const artifact=process.env.SEMIO_TEST_ARTIFACT_DIR;
const launcher=process.env.SEMIO_TEST_FLEET_MEMORY_LAUNCHER;
const now=fixture.nowMs;
const bound=schema.definitions.Policy.const.readers.maximumMemoryRecordBytes;

function inputs(store:string){
 const origins=join(store,"v1","origins"),alarm=fixture.alarm;
 const mirrors: Record<string,unknown>={
  state:{...fixture.state,lastAlarms:[{...alarm,action:"suspend",text:{en:"earlier",de:"früher"}},{...alarm},{...alarm,atMs:alarm.atMs-1000}]},
  absent:{version:1,atMs:now-9000,absent:true},
  future:{...fixture.state,atMs:now+1000,mode:"observe"},
  extra:{...fixture.state,unexpected:true},
  oversized:{...fixture.state,code:"x".repeat(bound)},
 };
 for(const row of fixture.cases){
  const origin=join(origins,row.origin),mirror=join(origin,"memory.json");
  mkdirSync(origin,{recursive:true});
  if(row.form==="torn")writeFileSync(mirror,'{"version":1, "atMs":');
  else if(Object.hasOwn(mirrors,row.form))writeFileSync(mirror,JSON.stringify(mirrors[row.form]));
 }
 writeFileSync(join(origins,"stray.json"),"{}");
 mkdirSync(join(origins,".unadmitted"));
 return {origins,mirrors};
}

test.skipIf(!worker||!artifact)("native memory mirrors match the retained reader, Ajv and SQLite",async()=>{
 const store=mkdtempSync(join(artifact!,"fm-")),db=new Database(":memory:");
 try{
  const {origins,mirrors}=inputs(store);
  const validateMirror=new Ajv({strict:false}).compile({definitions:warden.definitions,$ref:"#/definitions/Mirror"});
  for(const name of ["state","absent","future","oversized"])expect(validateMirror(mirrors[name]),JSON.stringify(validateMirror.errors)).toBe(true);
  expect(validateMirror(mirrors.extra)).toBe(false);
  const environment={SEMIO_FLEET_ORIGIN:"g1-test-local",SEMIO_HOST_CAPACITY_DIRECTORY:join(store,"no-own-warden"),SEMIO_FLEET_STORE_ROOT:store};
  const context={root:store,environment,language:"en" as const,now:()=>now};
  const native={...context,environment:{...environment,SEMIO_FLEET_NATIVE_READER:worker,SEMIO_FLEET_NATIVE_MEMORY:"1"}};
  const reference=await readFleetMemoryV1(context),actual=await readFleetMemoryV1(native);
  expect(actual).toEqual(reference);
  expect(actual.memory?.local).toBeNull();
  for(const row of fixture.cases){
   const memory=actual.memory?.origins[row.origin];
   expect([memory?.ageSeconds??null,memory?.level??null,memory?.lastAlarm?.text.en??null]).toEqual([row.ageSeconds,row.level,row.alarm]);
   if(memory!==null&&memory!==undefined){
    const value=mirrors[row.form] as typeof fixture.state;
    const age=db.query("SELECT max(0,cast((?1-?2)/1000 as integer)) age").get(now,value.atMs) as {age:number};
    expect(memory.ageSeconds).toBe(age.age);
   }
  }
  expect(Object.keys((await readFleetMemoryV1({...native,workerOrigin:"g1-server"})).memory!.origins)).toEqual(["g1-server"]);
  const child=Bun.spawn([worker!,"--read-fleet","memory",store,String(now),"","g1-active"],{stdout:"pipe",stderr:"pipe"});
  const [lines,error,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
  expect([exit,error]).toEqual([0,""]);
  const frames=lines.trim().split("\n").map(line=>JSON.parse(line));
  const validateFrame=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/WorkerMemoryReadMessage"});
  for(const frame of frames)expect(validateFrame(frame),JSON.stringify(validateFrame.errors)).toBe(true);
  expect(frames[0].origins).toEqual(Object.keys(actual.memory!.origins));
  expect(frames.some(frame=>frame.type==="memory"&&frame.origin==="g1-active")).toBe(false);
  expect(frames.at(-1)).toEqual({type:"complete",complete:true});
  const controller=new AbortController();
  await expect(readFleetMemoryV1({...native,signal:controller.signal,publish:facts=>{
   if(Object.keys(facts.memory!.origins).length>0)controller.abort();
  }})).rejects.toThrow();
  if(process.platform!=="win32"){
   symlinkSync(join(origins,"g1-active","memory.json"),join(origins,"g1-missing","memory.json"));
   symlinkSync(join(origins,"g1-active"),join(origins,"g1-linked"));
   expect((await readFleetMemoryV1(native)).memory!.origins["g1-missing"]).toBeNull();
   expect(Object.hasOwn((await readFleetMemoryV1(native)).memory!.origins,"g1-linked")).toBe(false);
   renameSync(join(store,"v1"),join(store,"retired"));
   symlinkSync(join(store,"retired"),join(store,"v1"));
   await expect(readFleetMemoryV1(native)).rejects.toThrow();
   rmSync(join(store,"v1"));
   renameSync(join(store,"retired"),join(store,"v1"));
  }
  const maximum=schema.definitions.WorkerMemoryReadMessage.oneOf[0]!.properties.origins!.maxItems;
  for(let i=0;i<maximum;i++)mkdirSync(join(origins,"g2-"+i));
  await expect(readFleetMemoryV1(native)).rejects.toThrow();
  expect(Object.keys((await readFleetMemoryV1({...native,workerOrigin:"g1-server"})).memory!.origins)).toEqual(["g1-server"]);
 }finally{db.close();rmSync(store,{recursive:true,force:true});}
});

test.skipIf(!worker||!launcher||!artifact)("public fleet workers uses native memory from the admitted store",async()=>{
 const store=mkdtempSync(join(artifact!,"pm-"));
 try{
  const {origins}=inputs(store);
  for(const row of fixture.cases){
   const directory=join(origins,row.origin);
   writeFileSync(join(directory,"ready.json"),JSON.stringify({updatedMs:Date.now(),state:"ready",ready:true,platform:"linux"}));
  }
  const base={...process.env,SEMIO_REPO_PROFILE:"1",SEMIO_FLEET_ORIGIN:"g1-test-local",SEMIO_HOST_CAPACITY_DIRECTORY:join(store,"no-own-warden"),SEMIO_FLEET_STORE_ROOT:store};
  for(const [language,origin] of [["en",undefined],["de","g1-active"]] as const){
   const run=async(native:boolean)=>{
    const env=native?{...base,SEMIO_FLEET_NATIVE_READER:worker,SEMIO_FLEET_NATIVE_MEMORY:"1"}:base;
    const start=performance.now();
    const child=Bun.spawn([launcher!,"--language="+language,"fleet","status","--section=workers","--json",...origin?["--origin="+origin]:[]],{env,stdout:"pipe",stderr:"pipe"});
    const [stdout,stderr,exit]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
    expect(exit,stderr).toBe(0);
    const output=JSON.parse(stdout).sections.workers;
    for(const row of output.rows){
     delete row.recordAgeSeconds;
     delete row.heartbeatAgeSeconds;
     if(row.memory)delete row.memory.ageSeconds;
    }
    return {output,stderr,ms:performance.now()-start};
   };
   const reference=await run(false),actual=await run(true);
   expect(actual.stderr).toContain("tool.fleet.workers.native-memory");
   expect(actual.output).toEqual(reference.output);
   expect(actual.output.rows.find((row:{origin:string})=>row.origin==="g1-active").memory.lastAlarm.text.en).toBe("cancelled");
   console.log(language,Math.round(reference.ms),Math.round(actual.ms));
  }
 }finally{rmSync(store,{recursive:true,force:true});}
});
