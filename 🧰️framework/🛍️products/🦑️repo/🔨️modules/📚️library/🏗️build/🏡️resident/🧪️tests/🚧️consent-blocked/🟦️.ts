/** 🚧️ Contract: a door that macOS keeps from a checkout in a protected folder ends with a typed fault in English and German; the child probe reports EPERM as denied and a hang as waiting, every other root passes. The judgement equals an independent Python model, the real child runs against a scratch checkout.
 * @see ../../🔐️consent/🚧️blocked/🧬️schema/🔣️.json
 * @see ../../🔐️consent/🚧️blocked/🔎️child/🟨️.mjs */
import {expect,test} from "bun:test";
import {fork,spawnSync} from "node:child_process";
import {EventEmitter} from "node:events";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import Ajv from "ajv";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {consentBlockedFaultV1,consentBlockedWindowV1,gateConsentBlockedV1,judgeConsentChildV1,probeConsentBlockedV1} from "../../🔐️consent/🚧️blocked/🟨️.mjs";
import schema from "../../🔐️consent/🚧️blocked/🧬️schema/🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3",policy=schema.definitions.Policy.const,child=fileURLToPath(new URL("../../🔐️consent/🚧️blocked/🔎️child/🟨️.mjs",import.meta.url));
const messages=[{read:"ok",write:"ok"},{read:"EPERM",write:"ok"},{read:"ok",write:"EPERM"},{read:"EACCES",write:"ENOENT"},{read:"EPERM",write:"EPERM"},undefined];

test("the judgement of the child equals an independent Python model",()=>{
 const model=`import json,sys
for message in json.load(sys.stdin):
    denied=[step for step in ("read","write") if message and message.get(step)=="EPERM"]
    print(json.dumps(denied[0] if denied else None))`;
 const run=spawnSync(python,["-I","-c",model],{input:JSON.stringify(messages.map(message=>message??null)),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const expected=run.stdout.trim().split("\n").map(line=>JSON.parse(line) as "read"|"write"|"start"|null);
 messages.forEach((message,index)=>{
  const verdict=judgeConsentChildV1(message,{root:"/r",folder:"Documents"});
  expect(verdict.state==="denied"?verdict.step:null,JSON.stringify(message)).toBe(expected[index]);
 });
});

test("the window is the schema bound unless the environment names at least 50 ms",()=>{
 expect(consentBlockedWindowV1({})).toBe(policy.timeoutMilliseconds);
 expect(consentBlockedWindowV1({[policy.timeoutEnvironment]:"49"})).toBe(policy.timeoutMilliseconds);
 expect(consentBlockedWindowV1({[policy.timeoutEnvironment]:"50"})).toBe(50);
});

test("a scripted child gives denied, waiting and ok; a root outside the protected folders is not probed",async()=>{
 const scripted=(send:(child:EventEmitter)=>void)=>((_script:string)=>{const emitter=Object.assign(new EventEmitter(),{kill:()=>true,unref:()=>{},channel:undefined});setImmediate(()=>send(emitter));return emitter;}) as never;
 const options=(start:never,timeoutMilliseconds=2000)=>({platform:"darwin",home:"/Users/dev",start,timeoutMilliseconds});
 const denied=await probeConsentBlockedV1("/Users/dev/Documents/semio",options(scripted(emitter=>{emitter.emit("message",{at:"read"});emitter.emit("message",{done:true,read:"EPERM",write:"ok"});})));
 expect([denied.state,denied.cause,denied.step]).toEqual(["denied","denied","read"]);
 const waiting=await probeConsentBlockedV1("/Users/dev/Desktop/semio",options(scripted(emitter=>emitter.emit("message",{at:"write"})),60));
 expect([waiting.state,waiting.cause,waiting.step]).toEqual(["waiting","timeout","write"]);
 expect((await probeConsentBlockedV1("/Users/dev/Documents/semio",options(scripted(emitter=>emitter.emit("message",{done:true,read:"ok",write:"ok"}))))).state).toBe("ok");
 expect((await probeConsentBlockedV1("/Users/dev/code/semio",options(scripted(()=>{})))).state).toBe("unprotected");
 expect((await probeConsentBlockedV1("/home/dev/Documents/semio",{...options(scripted(()=>{})),platform:"linux"})).state).toBe("unprotected");
});

test("a blocked verdict becomes a typed fault in both languages that names the binary, and a passing one is no fault",async()=>{
 const verdict={state:"denied" as const,folder:"Documents",cause:"denied" as const,step:"read" as const,place:"/Users/dev/Documents/semio",error:"EPERM"};
 const fault=consentBlockedFaultV1(verdict,{root:"/Users/dev/Documents/semio",binary:"/Users/dev/.local/bin/repo",door:"cli",now:()=>7});
 expect([fault.fault,fault.exit,fault.door,fault.cause,fault.step,fault.atMs]).toEqual(["consent-blocked",4,"cli","denied","read",7]);
 for(const text of [fault.en,fault.de,fault.userStep.en,fault.userStep.de])expect(text.length).toBeGreaterThan(0);
 expect(fault.en).toContain("/Users/dev/.local/bin/repo");expect(fault.de).toContain("/Users/dev/.local/bin/repo");
 expect(() => consentBlockedFaultV1({state:"ok",folder:"Documents"},{root:"/r",binary:"b",door:"cli"})).toThrow();
 const gate=(state:"ok"|"denied")=>gateConsentBlockedV1("/Users/dev/Documents/semio",{door:"cli",binary:"/b/repo",platform:"darwin",home:"/Users/dev",environment:{HOME:"/Users/dev"},probe:async()=>state==="ok"?{state:"ok",folder:"Documents"}:verdict,digest:()=>"d",stamp:()=>"s"} as never);
 expect((await gate("denied")).fault?.cause).toBe("denied");
});

test("the real child reports ok for a writable scratch checkout and its messages satisfy the schema",()=>{
 const root=mkdtempSync(join(tmpdir(),"consent-child-"));
 try{
  writeFileSync(join(root,policy.readFile),"{}");mkdirSync(join(root,policy.writeDirectory),{recursive:true});
  const run=spawnSync(process.execPath,["-e",`const {fork}=require("node:child_process");const sent=[];const c=fork(${JSON.stringify(child)},[${JSON.stringify(root)}],{stdio:["ignore","ignore","ignore","ipc"]});c.on("message",m=>sent.push(m));c.on("exit",()=>{console.log(JSON.stringify(sent));});`],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);
  const sent=JSON.parse(run.stdout) as unknown[],validate=new Ajv({strict:false}).compile({...schema,$ref:"#/definitions/ChildMessage"});
  expect(sent).toEqual([{at:"read"},{at:"write"},{done:true,read:"ok",write:"ok"}]);
  for(const message of sent)expect(validate(message),JSON.stringify(validate.errors)).toBe(true);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a probe child whose door went away ends by itself within the orphan bound and never spins on the dead channel",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"consent-orphan-"));
 try{
  writeFileSync(join(directory,policy.readFile),"{}");
  const started=Date.now(),process_=fork(child,[directory],{execPath:process.execPath,stdio:["ignore","ignore","ignore","ipc"]});
  process_.once("message",()=>{process_.disconnect();});
  const code=await new Promise<number|null>(done=>{const timer=setTimeout(()=>{try{process_.kill("SIGKILL");}catch{}done(-1);},policy.orphanMilliseconds*3);process_.once("exit",value=>{clearTimeout(timer);done(value);});});
  expect(code).not.toBe(-1);
  expect(Date.now()-started).toBeLessThan(policy.orphanMilliseconds*2);
 }finally{rmSync(directory,{recursive:true,force:true});}
});

