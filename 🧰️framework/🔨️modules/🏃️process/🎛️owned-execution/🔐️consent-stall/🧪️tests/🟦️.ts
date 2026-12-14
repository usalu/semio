import {expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {createConsentStallSamplerV1,createConsentStallWatcherV1,consentStallDueV1,consentStallRefusalV1,consentStallWindowV1,nativeStallWindowV1,nativeStepV1,processStateV1,startNativeStallWatchV1,CONSENT_STALL_POLICY_V1,type ConsentStallVerdictV1} from "../🟦️.ts";
import {registerConsentStallDefaultV1,runOwnedCommand} from "../../🟦️.ts";
import {renderRepoErrorV1,repoErrorExitCodeV1,isRepoErrorV1} from "../../../🏗️build/🗣️language/🚨️error/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

type Step=Readonly<{at:number;work:boolean;consent?:"ok"|"waiting"|"denied"}>;
const folder="Documents";

test("the cases fit the schema (validated with a third-party validator)",()=>{
  const ajv=new Ajv({strict:false}),validate=ajv.compile({...schema.definitions.Case,definitions:schema.definitions});
  for(const row of fixture.cases)expect(validate(row),row.name+" "+JSON.stringify(validate.errors)).toBe(true);
  expect(ajv.validate({...schema.definitions.Verdict},{state:"waiting",folder})).toBe(true);
  expect(ajv.validate({...schema.definitions.Verdict},{state:"ok",folder})).toBe(false);
});

for(const row of fixture.cases)test(`consent stall rule: ${row.name}`,async()=>{
  let clock=0,current:Step={at:0,work:true};const checked:number[]=[];let refused=null as number|null;
  const watcher=createConsentStallWatcherV1({now:()=>clock,noProgressMilliseconds:row.noProgressMilliseconds,checkCooldownMilliseconds:row.checkCooldownMilliseconds,sample:()=>current.work,check:async()=>{checked.push(clock);const state=current.consent??"ok";return state==="ok"?undefined:{state,folder} as ConsentStallVerdictV1;},onVerdict:()=>{refused??=clock;}});
  for(const step of row.steps as readonly Step[]){clock=step.at;current=step;await watcher.step();}
  expect(checked).toEqual(row.checkedAt);expect(refused as unknown).toBe(row.refusedAt);
});

test("the pure rule asks only after the window and outside the cooldown",()=>{
  expect(consentStallDueV1({idleMilliseconds:29999,sinceCheckMilliseconds:null},30000,60000)).toBe(false);
  expect(consentStallDueV1({idleMilliseconds:30000,sinceCheckMilliseconds:null},30000,60000)).toBe(true);
  expect(consentStallDueV1({idleMilliseconds:90000,sinceCheckMilliseconds:59999},30000,60000)).toBe(false);
  expect(consentStallDueV1({idleMilliseconds:90000,sinceCheckMilliseconds:60000},30000,60000)).toBe(true);
  expect(consentStallDueV1({idleMilliseconds:CONSENT_STALL_POLICY_V1.noProgressMilliseconds,sinceCheckMilliseconds:null})).toBe(true);
});

test("the window comes from the environment only as a whole number of at least one second",()=>{
  expect(consentStallWindowV1({SEMIO_CONSENT_STALL_MS:"5000"})).toBe(5000);
  for(const value of ["999","abc","1.5","-4000",""])expect(consentStallWindowV1({SEMIO_CONSENT_STALL_MS:value})).toBe(CONSENT_STALL_POLICY_V1.noProgressMilliseconds);
  expect(consentStallWindowV1({})).toBe(CONSENT_STALL_POLICY_V1.noProgressMilliseconds);
});

test("the sampler counts CPU growth of the whole tree and output as work and an unreadable tree as work",()=>{
  let cpu:number|undefined=1000,tree:readonly number[]|undefined=[11,12],output=0;const asked:(readonly number[])[]=[];
  const sample=createConsentStallSamplerV1({pid:10,children:()=>tree,cpu:pids=>{asked.push(pids);return cpu;},activityAt:()=>output});
  expect(sample(1)).toBe(true);expect(asked[0]).toEqual([10,11,12]);
  expect(sample(2)).toBe(false);
  cpu=1500;expect(sample(3)).toBe(false);
  cpu=3100;expect(sample(4)).toBe(true);
  expect(sample(5)).toBe(false);
  output=6;expect(sample(7)).toBe(true);
  expect(sample(8)).toBe(false);
  cpu=undefined;expect(sample(9)).toBe(true);
  cpu=3100;tree=undefined;expect(sample(10)).toBe(true);
});

test("the refusal is the retryable consent code with both languages and exit status 4",()=>{
  const waiting=consentStallRefusalV1("native-dependencies:cargo","/Users/x/Documents/semio",{state:"waiting",folder});
  expect(isRepoErrorV1(waiting)).toBe(true);expect(waiting.code).toBe("consent");expect(waiting.key).toBe("process.execution.consent-waiting");expect(repoErrorExitCodeV1(waiting.code)).toBe(4);
  expect(renderRepoErrorV1(waiting,"en")).toContain("macOS is waiting for you to allow access to your Documents folder");expect(renderRepoErrorV1(waiting,"en")).toContain("run the command again");
  expect(renderRepoErrorV1(waiting,"de")).toContain("macOS wartet darauf, dass du den Zugriff auf deinen Ordner Documents erlaubst");expect(renderRepoErrorV1(waiting,"de")).toContain("erneut aus");
  const denied=consentStallRefusalV1("x","/r",{state:"denied",folder,place:"/r/inner"});
  expect(denied.key).toBe("process.execution.consent-denied");expect(renderRepoErrorV1(denied,"en")).toContain("/r/inner");expect(renderRepoErrorV1(denied,"de")).toContain("/r/inner");
});

const idleChild="setTimeout(()=>{},60000)";

test("the registered consent watch applies to its checkout and yields to explicit command policy",async()=>{
  const validate=new Ajv({strict:true}).compile(schema.definitions.OwnedDefaultCase);
  const root=process.cwd(),bin=mkdtempSync(join(tmpdir(),"consent-native-")),native=join(bin,"rustc");
  symlinkSync(process.execPath,native);
  const accepted=(state:"waiting"|"denied")=>({root,noProgressMilliseconds:300,sampleMilliseconds:100,check:async()=>({state,folder})});
  try{
    for(const row of fixture.ownedDefaults){
      expect(validate(row),JSON.stringify(validate.errors)).toBe(true);
      let lookedUp=0;
      registerConsentStallDefaultV1(cwd=>{lookedUp++;return cwd===root&&row.scope==="registered"?accepted("waiting"):undefined;});
      const code=row.refusal===null?"":idleChild;
      const error=await runOwnedCommand(native,["-e",code],root,"default-consent-fixture",0,{stdout:"ignore",progressIntervalMs:60000,...row.override?{consentStall:accepted("denied")}:{} }).then(()=>undefined,reason=>reason);
      expect(lookedUp).toBe(row.override?0:1);
      if(row.refusal===null)expect(error).toBeUndefined();
      else{
        expect(isRepoErrorV1(error)).toBe(true);
        expect(error.key).toBe(`process.execution.consent-${row.refusal}`);
      }
    }
  }finally{registerConsentStallDefaultV1(undefined);rmSync(bin,{recursive:true,force:true});}
},30000);

test("an idle child whose consent is pending is ended with the retryable refusal instead of hanging",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"consent-stall-")),began=Date.now();let asked=0;
  try{
    const run=runOwnedCommand(process.execPath,["-e",idleChild],directory,"stall-fixture",0,{stdout:"ignore",progressIntervalMs:60000,consentStall:{root:directory,noProgressMilliseconds:300,sampleMilliseconds:100,checkCooldownMilliseconds:60000,check:async()=>{asked++;return{state:"waiting",folder};}}});
    const error=await run.then(()=>undefined,reason=>reason);
    expect(isRepoErrorV1(error)).toBe(true);expect(error.code).toBe("consent");expect(error.key).toBe("process.execution.consent-waiting");expect(error.values.label).toBe("stall-fixture");
    expect(asked).toBe(1);expect(Date.now()-began).toBeLessThan(20000);
  }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test("a child that cannot be killed is abandoned after the grace and the refusal still arrives",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"consent-stall-")),began=Date.now();
  try{
    const stubborn="process.on('SIGTERM',()=>{});process.on('SIGINT',()=>{});setTimeout(()=>{},60000)";
    const error=await runOwnedCommand(process.execPath,["-e",stubborn],directory,"stuck-fixture",0,{stdout:"ignore",progressIntervalMs:60000,consentStall:{root:directory,noProgressMilliseconds:300,sampleMilliseconds:100,check:async()=>({state:"waiting",folder})}}).then(()=>undefined,reason=>reason);
    expect(error.code).toBe("consent");expect(Date.now()-began).toBeLessThan(25000);
  }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test("an idle child whose consent is fine is left alone and completes",async()=>{
  const directory=mkdtempSync(join(tmpdir(),"consent-stall-"));let asked=0;
  try{
    await runOwnedCommand(process.execPath,["-e","setTimeout(()=>{},1500)"],directory,"fine-fixture",0,{stdout:"ignore",progressIntervalMs:60000,consentStall:{root:directory,noProgressMilliseconds:300,sampleMilliseconds:100,check:async()=>{asked++;return undefined;}}});
    expect(asked).toBeGreaterThanOrEqual(1);
  }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test("only native programs have the stall watch, judged by their file name", () => {
  for(const row of fixture.native.programs)expect(nativeStepV1(row.program),row.program).toBe(row.native);
});

test("the native stall window comes from the environment only as a whole number of at least one second", () => {
  for(const row of fixture.native.windows)expect(nativeStallWindowV1(row.environment),JSON.stringify(row.environment)).toBe(row.expect);
});

test("the process state is bounded in rows and characters and says unavailable when no table answers", () => {
  const rows=Array.from({length:fixture.native.rows.count},(_,index)=>`${index} 1 S - 00:01 00:00 ${"x".repeat(fixture.native.rows.characters)}`);
  const state=processStateV1([1,2],()=>rows.join("\n")).split("\n");
  expect(state.length).toBe(fixture.native.rows.expectRows);for(const row of state)expect(row.length).toBeLessThanOrEqual(fixture.native.rows.expectCharacters);
  expect(processStateV1([1],()=>undefined)).toBe("unavailable");expect(processStateV1([1],()=>"  \n")).toBe("unavailable");expect(processStateV1([],()=>"never")).toBe("unavailable");
});

test("the stalled refusal is the typed stall with the process state in both languages", () => {
  const refusal=consentStallRefusalV1("cargo:build","/r",{state:"stalled",folder:"",processState:"41 1 S+ - 20:01 0:00 cargo build"},1_200_000);
  expect(isRepoErrorV1(refusal)).toBe(true);expect(refusal.code).toBe("stalled");expect(refusal.key).toBe("process.execution.stalled");
  expect(renderRepoErrorV1(refusal,"en")).toContain("no CPU and wrote no output for 20 min");expect(renderRepoErrorV1(refusal,"en")).toContain("41 1 S+ - 20:01 0:00 cargo build");
  expect(renderRepoErrorV1(refusal,"de")).toContain("seit 20 min weder CPU verbraucht noch etwas ausgegeben");expect(renderRepoErrorV1(refusal,"de")).toContain("41 1 S+ - 20:01 0:00 cargo build");
});

test("the native watch hands one stalled verdict with the state of the whole tree once the window passed without work", async () => {
  let clock=0;const verdicts:ConsentStallVerdictV1[]=[],tables:(readonly number[])[]=[];
  const stop=startNativeStallWatchV1({pid:10,onVerdict:verdict=>verdicts.push(verdict),noProgressMilliseconds:1000,sampleMilliseconds:20,children:()=>[11,12],cpu:()=>5000,activityAt:()=>0,now:()=>clock,table:pids=>{tables.push(pids);return"10 1 S - 0:01 0:00 cargo\n11 10 S - 0:01 0:00 rustc";}});
  try{
    clock=500;await new Promise(done=>setTimeout(done,80));expect(verdicts).toEqual([]);
    clock=1600;await new Promise(done=>setTimeout(done,150));
    expect(verdicts.length).toBe(1);expect(verdicts[0]).toMatchObject({state:"stalled",folder:""});expect(verdicts[0]!.processState).toContain("rustc");
    expect(tables[0]).toEqual([10,11,12]);
  }finally{stop();}
});

test("a native step without CPU and output is ended with the typed stall and its process state instead of hanging", async () => {
  if(process.platform==="win32")return;
  const directory=mkdtempSync(join(tmpdir(),"native-stall-")),began=Date.now(),program=join(directory,"cc");
  try{
    writeFileSync(program,"#!/bin/sh\nsleep 60\n");chmodSync(program,0o755);
    const error=await runOwnedCommand(program,[],directory,"cc:fixture",0,{stdout:"ignore",progressIntervalMs:60000,stall:{noProgressMilliseconds:1000,sampleMilliseconds:100}}).then(()=>undefined,reason=>reason);
    expect(isRepoErrorV1(error)).toBe(true);expect(error.code).toBe("stalled");expect(error.key).toBe("process.execution.stalled");expect(error.values.label).toBe("cc:fixture");
    expect(String(error.values.state)).toContain("sleep");expect(Date.now()-began).toBeLessThan(25000);
  }finally{rmSync(directory,{recursive:true,force:true});}
},30000);

test("a script that waits is never judged stalled and a native step with the watch off completes", async () => {
  if(process.platform==="win32")return;
  const directory=mkdtempSync(join(tmpdir(),"native-stall-")),program=join(directory,"cc");
  try{
    await runOwnedCommand(process.execPath,["-e","setTimeout(()=>{},1500)"],directory,"wait-fixture",0,{stdout:"ignore",progressIntervalMs:60000,stall:{noProgressMilliseconds:300,sampleMilliseconds:100}});
    writeFileSync(program,"#!/bin/sh\nsleep 2\n");chmodSync(program,0o755);
    await runOwnedCommand(program,[],directory,"off-fixture",0,{stdout:"ignore",progressIntervalMs:60000,stall:false});
  }finally{rmSync(directory,{recursive:true,force:true});}
},30000);
