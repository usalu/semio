import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {CATALOG_LANGUAGES_V1,placeholdersV1,textV1} from "../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import type {LandRemotePortV1} from "../../🚉️land/🛰️remote/🟦️.ts";
import {runTypecheckCliV1} from "../../🔬️typecheck/⌨️command/🟦️.ts";
import typecheckPolicy from "../../🔬️typecheck/🔣️.json" with {type:"json"};
import typecheckSchema from "../../🔬️typecheck/🧬️schema/🔣️.json" with {type:"json"};
import {renderTypecheckResultV1,type TypecheckResultV1} from "../../🔬️typecheck/🟦️.ts";
import {FLEET_RUN_TEXTS_V1} from "../📖️texts/🟦️.ts";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import texts from "../📖️texts/🔣️.json" with {type:"json"};
import corpus from "./🧫️fixtures/🔣️.json" with {type:"json"};
import {fleetIdentityV1,fleetRanLineV1,fleetRouteV1,parseTypecheckTailV1,readFleetRunPolicyV1,typecheckViaFleetV1,validateFleetRunDocumentV1,type FleetRequestV1} from "../🟦️.ts";

const oracle=join(import.meta.dir,"🐍️oracle.py"),ajv=new Ajv({strict:false,allowUnionTypes:true});
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-fleet-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const pythonDecisions=(requests:readonly FleetRequestV1[])=>{const run=spawnSync("python3",["-I",oracle,join(import.meta.dir,"..","🔣️.json")],{input:JSON.stringify(requests),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const failedResult:TypecheckResultV1={version:1,status:"failed",seconds:4.5,files:3,importers:2,truncated:false,errors:1,elsewhere:5,drift:[{declaration:"a/x.d.mts",script:"a/x.mjs",kind:"undeclared",name:"gone"},{declaration:"a/y.d.mts",script:"a/y.mjs",kind:"arity",name:"f",found:"2",expected:"3"}],diagnostics:[{file:"a/🟦️.ts",line:3,column:7,code:"TS2322",message:"Type 'number' is not assignable to type 'string'.",checked:true}]};
const passedResult:TypecheckResultV1={version:1,status:"passed",seconds:12.25,files:7,importers:4,truncated:false,errors:0,elsewhere:1,drift:[],diagnostics:[]};

test("the policy and the case table satisfy their closed schema under the in-repo validator and under Ajv, and both reject the same mutations",()=>{
 const check=ajv.compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});
 expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);
 expect(validateFleetRunDocumentV1("Policy",policy)).toEqual([]);
 expect(readFleetRunPolicyV1()).toBe(policy as never);
 expect(validateFleetRunDocumentV1("Cases",corpus)).toEqual([]);
 const mutations:Record<string,(value:any)=>void>={extra:value=>{value.extra=1;},noMode:value=>{delete value.mode;},badVariable:value=>{value.mode.variable="lower";},zeroPoll:value=>{value.wait.pollSeconds=0;},tooMany:value=>{value.identity.maximumEntries=513;},tooManyPaths:value=>{value.gate.maximumPaths=513;},badOption:value=>{value.commands.typecheck.localOptions=["no-dashes"];},duplicate:value=>{value.commands.typecheck.localOptions=["--dry-run","--dry-run"];},unknownCommand:value=>{value.commands.cargo={localOptions:[]};}};
 for(const [name,mutate] of Object.entries(mutations)){
  const copy=JSON.parse(JSON.stringify(policy));
  mutate(copy);
  expect(check(copy),name).toBe(false);
  expect(validateFleetRunDocumentV1("Policy",copy).length,name).toBeGreaterThan(0);
 }
});

test("the texts exist in English and German with the same placeholders, and the Ran definition of the result schema is the one of the fleet-run schema",()=>{
 for(const [key,message] of Object.entries(texts.messages)){
  expect(CATALOG_LANGUAGES_V1.map(language=>[...placeholdersV1((message as Record<string,string>)[language]!)].sort().join(",")).filter((value,index,all)=>value!==all[0]),key).toEqual([]);
  for(const language of CATALOG_LANGUAGES_V1)expect(textV1(FLEET_RUN_TEXTS_V1.catalog,key as never,language,Object.fromEntries(placeholdersV1((message as Record<string,string>)[language]!).map(name=>[name,"x"])))).toBeTypeOf("string");
 }
 const strip=({description:_description,...rest}:Record<string,unknown>)=>rest;
 expect(strip(typecheckSchema.definitions.Ran as never)).toEqual(strip(schema.definitions.Ran as never));
});

test("the routing decision equals the hand-written case table, the Python oracle on that table, and the oracle on every combination of options, local flag and offload mode",()=>{
 for(const row of corpus.cases)expect(fleetRouteV1(row.request as FleetRequestV1),row.id).toEqual(row.decision as never);
 expect(pythonDecisions(corpus.cases.map(row=>row.request as FleetRequestV1))).toEqual(corpus.cases.map(row=>row.decision));
 const names=["--json","--dry-run","--no-importers","--all-errors","--declarations"],requests:FleetRequestV1[]=[];
 for(let mask=0;mask<1<<names.length;mask++)for(const local of [false,true])for(const mode of [undefined,"auto","never","always"]){
  const flags=names.filter((_,index)=>mask>>index&1);
  for(const ordered of [flags,[...flags].reverse()])requests.push({command:"typecheck",flags:ordered,words:[],local,...mode===undefined?{}:{mode}});
 }
 expect(requests.length).toBe(512);
 const expected=pythonDecisions(requests);
 requests.forEach((request,index)=>expect(fleetRouteV1(request),JSON.stringify(request)).toEqual(expected[index]));
 for(const request of requests)expect(validateFleetRunDocumentV1("Request",request)).toEqual([]);
 for(const row of expected)expect(validateFleetRunDocumentV1("Decision",row)).toEqual([]);
});

test("the identity delta carries exactly the files modified within the window, newest first up to the maximum, with this machine's digest as base and result, and the first named file as the sample when none was modified",scratch(directory=>{
 write(directory,"a/new.ts","new");write(directory,"a/newer.ts","newer");write(directory,"a/old.ts","old");write(directory,"a/dir/x.ts","x");
 const now=Date.now();
 utimesSync(join(directory,"a/new.ts"),new Date(now-5_000),new Date(now-5_000));utimesSync(join(directory,"a/newer.ts"),new Date(now-1_000),new Date(now-1_000));utimesSync(join(directory,"a/old.ts"),new Date(now-3_600_000),new Date(now-3_600_000));
 const changeset=fleetIdentityV1(directory,["a/new.ts","a/old.ts","a/newer.ts","a/missing.ts","a/dir"],now);
 expect(changeset.entries.map(entry=>[entry.path,entry.op,entry.base,entry.after])).toEqual([["a/new.ts","write",sha("new"),sha("new")],["a/newer.ts","write",sha("newer"),sha("newer")]]);
 expect(new TextDecoder().decode(changeset.bytes.get("a/new.ts"))).toBe("new");
 expect(changeset.stage.bases).toEqual({"a/new.ts":sha("new"),"a/newer.ts":sha("newer")});
 const capped=fleetIdentityV1(directory,["a/new.ts","a/newer.ts"],now,{...policy,identity:{...policy.identity,maximumEntries:1}});
 expect(capped.entries.map(entry=>entry.path)).toEqual(["a/newer.ts"]);
 expect(fleetIdentityV1(directory,["a/old.ts","a/new.ts"],now+10_000_000).entries.map(entry=>entry.path)).toEqual(["a/old.ts"]);
 expect(fleetIdentityV1(directory,["a/missing.ts"],now).entries).toEqual([]);
}));

test("the printed result of a run is read back into its closed result in both languages, rows cut off at the head are skipped, and a tail without totals is not a result",()=>{
 for(const result of [failedResult,passedResult])for(const language of ["en","de"] as const){
  const printed=renderTypecheckResultV1(result,language);
  expect(parseTypecheckTailV1("typecheck: checking 3 files\n"+printed+"\n")).toEqual(result);
  if(result.diagnostics.length)expect(parseTypecheckTailV1("...rows before this one were cut off\n"+printed.split("\n").slice(1).join("\n"))).toEqual({...result,diagnostics:[]});
 }
 expect(parseTypecheckTailV1(renderTypecheckResultV1(failedResult,"en").split("\n").slice(0,-1).join("\n"))).toBeUndefined();
 expect(parseTypecheckTailV1("")).toBeUndefined();
});

const remoteReturning=(outcome:Awaited<ReturnType<LandRemotePortV1>>,seen:Parameters<LandRemotePortV1>[0][]=[]):LandRemotePortV1=>async request=>{seen.push(request);return outcome;};
const verdictOf=(result:TypecheckResultV1,language:"en"|"de"="en")=>({kind:"verdict" as const,worker:"g1-m07",seconds:result.seconds,passed:result.status==="passed",lines:[],tail:"typecheck: checking\n"+renderTypecheckResultV1(result,language)});

test("the fleet type check ships the named files as the identity delta through the port of the land gate and reads the worker's printed result",scratch(async directory=>{
 write(directory,"lib/b/🟦️.ts","b");write(directory,"lib/a/🟦️.ts","a");write(directory,"lib/a/🟨️.d.mts","d");write(directory,"lib/a/🟨️.mjs","m");
 const seen:Parameters<LandRemotePortV1>[0][]=[],lines:string[]=[],touched={check:["lib/b/🟦️.ts","lib/a/🟦️.ts"],pairs:[{script:"lib/a/🟨️.mjs",declaration:"lib/a/🟨️.d.mts"}]};
 const done=await typecheckViaFleetV1({root:directory,environment:{},touched,language:"en"},{remote:remoteReturning(verdictOf(failedResult),seen),notice:line=>lines.push(line)});
 expect(done.ran).toEqual({where:"fleet",worker:"g1-m07",seconds:4.5,reason:"auto",detail:""});
 expect(done.result).toEqual(failedResult);
 expect(seen.length).toBe(1);
 expect(seen[0]!.gate).toEqual({kind:"typecheck",paths:["lib/a/🟦️.ts","lib/a/🟨️.d.mts","lib/a/🟨️.mjs","lib/b/🟦️.ts"]});
 expect(seen[0]!.changeset.entries.map(entry=>entry.path)).toEqual(["lib/a/🟦️.ts","lib/a/🟨️.d.mts","lib/a/🟨️.mjs","lib/b/🟦️.ts"]);
 expect(lines).toEqual(["typecheck: asking the fleet for an idle worker"]);
 const german=await typecheckViaFleetV1({root:directory,environment:{},touched,language:"de"},{remote:remoteReturning(verdictOf(passedResult,"de"),seen),notice:line=>lines.push(line)});
 expect(german.result).toEqual(passedResult);
 expect(lines.at(-1)).toBe("typecheck: frage die Flotte nach einem freien Worker");
 expect(seen.at(-1)!.language).toBe("de");
}));

test("every other answer of the fleet is a local row with its reason, never a failure: nothing available, an unreadable or contradicting answer, a throwing port, no files",scratch(async directory=>{
 write(directory,"lib/a/🟦️.ts","a");
 const touched={check:["lib/a/🟦️.ts"],pairs:[]},ask=(remote:LandRemotePortV1,files=touched)=>typecheckViaFleetV1({root:directory,environment:{},touched:files,language:"en"},{remote});
 expect(await ask(remoteReturning({kind:"unavailable",reason:"no-idle-machine",detail:"No other machine has headroom"}))).toEqual({ran:{where:"local",reason:"no-idle-machine",detail:"No other machine has headroom"}});
 expect(await ask(remoteReturning({kind:"unavailable",reason:"no-endpoint",detail:""}))).toEqual({ran:{where:"local",reason:"no-endpoint",detail:""}});
 expect((await ask(remoteReturning({kind:"verdict",worker:"w",seconds:1,passed:true,lines:["garbage"],tail:"garbage"}))).ran).toMatchObject({where:"local",reason:"unreadable-result"});
 expect((await ask(remoteReturning({...verdictOf(failedResult),passed:true}))).ran).toMatchObject({where:"local",reason:"unreadable-result"});
 expect((await ask(async()=>{throw Error("boom");})).ran).toEqual({where:"local",reason:"fault",detail:"boom"});
 expect((await ask(remoteReturning(verdictOf(passedResult)),{check:[],pairs:[]})).ran).toEqual({where:"local",reason:"options",detail:"paths"});
 expect((await ask(remoteReturning(verdictOf(passedResult)),{check:Array.from({length:513},(_,index)=>"lib/f"+index+".ts"),pairs:[]})).ran,"more files than a gate carries").toEqual({where:"local",reason:"options",detail:"paths"});
 expect((await ask(remoteReturning(verdictOf(passedResult)),{check:["lib/missing/🟦️.ts"],pairs:[]})).ran).toEqual({where:"local",reason:"no-files",detail:"lib/missing/🟦️.ts"});
}));

const commandIn=(directory:string,fleet:typeof typecheckViaFleetV1,compiled:string[],status=0)=>{
 const out:string[]=[],notes:string[]=[];
 const run=async(args:string[],environment:Record<string,string>={},language="en")=>{out.length=0;notes.length=0;return runTypecheckCliV1(directory,args,{SEMIO_LANGUAGE:language,SEMIO_TYPECHECK_CACHE:join(directory,"cache"),...environment},line=>out.push(line),{directory,notice:line=>notes.push(line),fleet,run:{ensureCompiler:undefined,compile:async request=>{if(request.listOnly)return{status:0,output:""};compiled.push(request.configuration);return{status,output:""};}}});};
 return {run,out,notes};
};

test("the command runs on a worker by default and says where, here with --local, with an option the worker cannot carry, in a worker child and when nothing answered; the structured result carries the ran row",scratch(async directory=>{
 write(directory,"MODULE.bazel","");write(directory,"lib/a/🟦️.ts","export const a=1;");write(directory,typecheckPolicy.compiler.script,"");
 const asked:string[]=[],compiled:string[]=[];let answer:Awaited<ReturnType<typeof typecheckViaFleetV1>>={ran:{where:"fleet",worker:"g1-m03",seconds:2,reason:"auto",detail:""},result:passedResult};
 const fleet:typeof typecheckViaFleetV1=async input=>{asked.push(input.touched.check.join(","));return answer;};
 const {run,out,notes}=commandIn(directory,fleet,compiled);
 expect(await run(["lib/a/🟦️.ts"])).toBe(0);
 expect(asked).toEqual(["lib/a/🟦️.ts"]);expect(compiled).toEqual([]);
 expect(out.at(-1)).toMatch(/^typecheck: passed, 7 files/u);expect(notes.at(-1)).toBe("typecheck: ran on worker g1-m03 (2 s)");
 expect(await run(["--json","lib/a/🟦️.ts"])).toBe(0);
 expect(JSON.parse(out.join("\n"))).toMatchObject({status:"passed",files:7,ran:{where:"fleet",worker:"g1-m03",seconds:2,reason:"auto",detail:""}});
 answer={ran:{where:"fleet",worker:"g1-m03",seconds:5,reason:"auto",detail:""},result:failedResult};
 expect(await run(["lib/a/🟦️.ts"],{},"de")).toBe(1);
 expect(out.join("\n")).toContain("Fehler TS2322");expect(notes.at(-1)).toBe("typecheck: lief auf dem Worker g1-m03 (5 s)");
 const cases:[string[],Record<string,string>,string,string][]=[[["--local","lib/a/🟦️.ts"],{},"forced","typecheck: ran here, --local was given"],[["--no-importers","lib/a/🟦️.ts"],{},"options","typecheck: ran here, the option --no-importers needs the local run"],[["lib/a/🟦️.ts"],{SEMIO_TEST_FILE_OFFLOAD:"never"},"disabled","typecheck: ran here, the offload mode is off (SEMIO_TEST_FILE_OFFLOAD=never)"]];
 for(const [args,environment,reason,line] of cases){
  asked.length=0;compiled.length=0;
  expect(await run(args,environment)).toBe(0);
  expect(asked,reason).toEqual([]);expect(compiled.length,reason).toBe(1);expect(notes.at(-1),reason).toBe(line);
  expect(await run(["--json",...args],environment)).toBe(0);
  expect(JSON.parse(out.join("\n")).ran,reason).toMatchObject({where:"local",reason});
 }
 answer={ran:{where:"local",reason:"no-idle-machine",detail:"No other machine has headroom"}};
 asked.length=0;compiled.length=0;
 expect(await run(["lib/a/🟦️.ts"])).toBe(0);
 expect(asked.length).toBe(1);expect(compiled.length).toBe(1);expect(notes.at(-1)).toBe("typecheck: ran here, no worker had room within the wait");
 expect(await run(["lib/a/🟦️.ts"],{},"de")).toBe(0);expect(notes.at(-1)).toBe("typecheck: lief hier, kein Worker hatte innerhalb der Wartezeit Platz");
 answer={ran:{where:"local",reason:"cancelled",detail:""}};
 expect(await run(["lib/a/🟦️.ts"])).toBe(2);
}));

test("the line that says where a call ran names the worker or the reason in both languages, a reason the texts do not know included",()=>{
 expect(fleetRanLineV1("typecheck",{where:"fleet",worker:"w",seconds:1.5,reason:"auto",detail:""},"en")).toBe("typecheck: ran on worker w (1.5 s)");
 expect(fleetRanLineV1("typecheck",{where:"local",reason:"queue-timeout",detail:""},"de")).toBe("typecheck: lief hier, kein Worker übernahm es innerhalb der Wartezeit");
 expect(fleetRanLineV1("typecheck",{where:"local",reason:"worker-policy",detail:"x"},"en")).toBe("typecheck: ran here, the fleet did not run it (worker-policy: x)");
});
