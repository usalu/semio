import {expect,test} from "bun:test";
import Ajv from "ajv";
import {mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {join} from "node:path";
import {tmpdir} from "node:os";
import wardenSchema from "../../../🏗️build/🌡️host-capacity/🛡️warden/🧬️schema/🔣️.json" with {type:"json"};
import {publishWardenPauseV1,readWardenPauseV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";
import {wardenProcessStartV1,wardenProcessStoppedV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/📖️process/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import {ownedCommandElapsedV1,runOwnedCommand} from "../../🟦️.ts";
import {elapsedOutsideWardenPauseV1} from "../../../🏗️build/🌡️host-capacity/🛡️warden/⏸️pause/🟦️.ts";

for(const row of fixture.cases)test(row.id,()=>{
 const pause="pause" in row?row.pause:undefined;
 expect(ownedCommandElapsedV1(row.start,row.at,row.budget,pause)).toBe(row.elapsed);
 expect(elapsedOutsideWardenPauseV1(row.start,row.at,row.budget,pause)).toBe(row.elapsed);
});

test("unproved holds time out and lease expiry remains independent",async()=>{
 const control=(ms:number)=>{const end=performance.now()+ms;return{signal:new AbortController().signal,remainingMilliseconds:()=>end-performance.now(),publish:()=>{},yieldContinuation:async()=>{}};};
 const child=["-e","setTimeout(()=>{},2000)"];
 await expect(runOwnedCommand(process.execPath,child,process.cwd(),"unproved",80,{stdout:"ignore",deadline:control(1000),pauseObservation:{start:()=>()=>undefined}})).rejects.toThrow(/timed-out/);
 await expect(runOwnedCommand(process.execPath,child,process.cwd(),"outer",80,{stdout:"ignore",deadline:control(250),pauseObservation:{start:()=>{const start=Date.now();return()=>({suspendedAtMs:start});}}})).rejects.toThrow(/deadline-exhausted/);
},10000);

test("fixture follows an independent JSON schema",()=>{
 const schema={type:"object",required:["cases"],properties:{cases:{type:"array",minItems:1,items:{type:"object",required:["id","start","at","budget","elapsed"],properties:{id:{type:"string"},start:{type:"number"},at:{type:"number"},budget:{type:"number"},elapsed:{type:"number"},pause:{type:"object"}}}}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
});

test.skipIf(process.platform==="win32")("authenticated stop preserves recipe budget",async()=>{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"owned-pause-")),warden={pid:process.pid,start:wardenProcessStartV1(process.pid)},deadlineAt=performance.now()+5000;
 const deadline={signal:new AbortController().signal,remainingMilliseconds:()=>deadlineAt-performance.now(),publish:()=>{},yieldContinuation:async()=>{}};
 writeFileSync(join(root,wardenSchema.definitions.Policy.const.lockFile),JSON.stringify(warden),{mode:0o600});
 let pid=0,release:ReturnType<typeof setTimeout>|undefined;
 try{
  await runOwnedCommand(process.execPath,["-e","setTimeout(()=>{},70)"],process.cwd(),"held",300,{stdout:"ignore",deadline,pauseObservation:{start(child){
   pid=child;const subject={pid,start:wardenProcessStartV1(pid)},suspendedAtMs=Date.now(),write=(file:string,text:string)=>writeFileSync(file,text,{mode:0o600});
   publishWardenPauseV1(root,{version:1,subject,warden,suspendedAtMs},write);process.kill(pid,"SIGSTOP");
   expect(readWardenPauseV1(root,subject,suspendedAtMs+3600001,wardenProcessStartV1,wardenProcessStoppedV1)).toBeUndefined();
   release=setTimeout(()=>{publishWardenPauseV1(root,{version:1,subject,warden,suspendedAtMs,resumedAtMs:Date.now()},write);process.kill(pid,"SIGCONT");},600);
   return at=>readWardenPauseV1(root,subject,at,wardenProcessStartV1,wardenProcessStoppedV1,Date.now);
  }}});
 }finally{if(release)clearTimeout(release);if(pid)try{process.kill(pid,"SIGCONT");}catch{}rmSync(root,{recursive:true,force:true});}
},10000);
