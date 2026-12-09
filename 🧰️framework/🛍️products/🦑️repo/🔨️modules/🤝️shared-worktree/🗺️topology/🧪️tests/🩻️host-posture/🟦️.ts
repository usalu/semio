import {expect,test} from "bun:test";
import {join} from "node:path";
import {testPythonV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {PREFLIGHT_LIMITS_V1,WINDOWS_HOST_CHECKS_V1,parseWindowsHostFactsV1,preflightTextV1,windowsHostChecksV1,windowsHostScriptV1} from "../../⌨️command/🟦️.ts";
import law from "./🔣️.json" with {type:"json"};

const python=testPythonV1(),oracle=join(import.meta.dirname,"🐍️oracle.py");
const judged=(stdout:string,now:string)=>windowsHostChecksV1(parseWindowsHostFactsV1(stdout),Date.parse(now)).map(([id,outcome])=>[id,outcome.status,outcome.key,outcome.variables??{}]);

test("every case of the host posture law is judged as written, by the preflight and by the Python oracle",()=>{
 expect<string[]>([...WINDOWS_HOST_CHECKS_V1]).toEqual(law.checks);
 for(const item of law.cases)expect(judged(item.stdout,item.now),item.name).toEqual(item.expected);
 if(python){
  const run=Bun.spawnSync([python,"-I",oracle,"cases"],{stdout:"pipe",stderr:"pipe",windowsHide:true});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const found=JSON.parse(run.stdout.toString()) as Record<string,unknown>;
  for(const item of law.cases)expect(found[item.name],`${item.name} (oracle)`).toEqual(item.expected);
 }
});

test("every verdict of the law renders in English and German with all of its values",()=>{
 for(const item of law.cases)for(const [id,,key,variables] of item.expected as [string,string,string,Record<string,string|number>][])for(const language of["en","de"] as const){
  expect(preflightTextV1(language,`preflight.name.${id}`).length).toBeGreaterThan(0);
  expect(preflightTextV1(language,`preflight.${key}`,variables)).not.toContain("{");
 }
});

test.skipIf(process.platform!=="win32")("the host probe answers on this Windows machine without elevation, every value readable",()=>{
 const run=Bun.spawnSync(["powershell.exe","-NoProfile","-NonInteractive","-Command",windowsHostScriptV1(PREFLIGHT_LIMITS_V1.bugcheckWindowDays)],{stdout:"pipe",stderr:"pipe",windowsHide:true});
 expect(run.exitCode,run.stderr.toString()).toBe(0);
 const facts=parseWindowsHostFactsV1(run.stdout.toString());
 expect(facts.crashDump).not.toBeNull();
 expect(facts.standbyAcSeconds).not.toBeNull();
 expect(facts.hibernateAcSeconds).not.toBeNull();
 expect(facts.firmware).not.toBeNull();
 expect(facts.isolation).not.toBeNull();
 expect(facts.bugchecks).not.toBeNull();
 expect(facts.updated).not.toBeNull();
},60000);
