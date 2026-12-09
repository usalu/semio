import {expect,test} from "bun:test";
import Ajv from "ajv";
import {EventEmitter} from "node:events";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,readdirSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {
 CONSENT_BLOCKED_POLICY_V1,consentBlockedFaultV1,consentBlockedWindowV1,consentIdentityStateV1,gateConsentBlockedV1,judgeConsentChildV1,probeConsentBlockedV1,refuseConsentBlockedV1,rememberConsentGrantV1,resolveResponsibleBinaryV1,responsibleBinaryV1,
} from "../../🔐️consent/🚧️blocked/🟨️.mjs";
import {accessDirectoryV1} from "../../🔐️consent/🟨️.mjs";
import schema from "../../🔐️consent/🚧️blocked/🧬️schema/🔣️.json" with {type:"json"};
import readySchema from "../../../🌐️remote-execution/🛰️sidecar/🚦️ready/🧬️schema/🔣️.json" with {type:"json"};
import catalog from "../../../📖️texts/🔣️.json" with {type:"json"};
import nativeTexts from "../../🔐️consent/🚧️blocked/📖️texts/🔣️.json" with {type:"json"};
import corpus from "./🔣️.json" with {type:"json"};

const mac={platform:"darwin",home:corpus.home},root=corpus.root;

/** A stand-in for the forked probe child: it announces steps, then answers or stays parked like a call behind a consent dialog. */
const fakeChild=(script:(child:EventEmitter&{kill:(signal:string)=>void;unref:()=>void})=>void)=>{
 const killed:string[]=[],child=Object.assign(new EventEmitter(),{kill:(signal:string)=>{killed.push(signal);},unref:()=>undefined});
 setTimeout(()=>script(child),0);
 return{start:(()=>child) as never,killed};
};

test("the child's answers are judged the same way in every implementation: EPERM is the consent, everything else is no access problem",()=>{
 for(const row of corpus.judge)expect(judgeConsentChildV1(row.message,{root,folder:"Documents"}),row.name).toEqual(row.expect as never);
});

test("a call that never returns is a timeout that names the step it hung in, and the parked child is killed",async()=>{
 for(const row of corpus.hang){
  const {start,killed}=fakeChild(child=>{for(const at of row.announced)child.emit("message",{at});}),began=Date.now();
  expect(await probeConsentBlockedV1(root,{...mac,timeoutMilliseconds:80,start}),row.name).toEqual(row.expect as never);
  expect(Date.now()-began,row.name).toBeLessThan(3000);expect(killed,row.name).toEqual(["SIGKILL"]);
 }
});

test("an EPERM answer ends the probe at once with the denied verdict, without waiting for the bound",async()=>{
 const {start}=fakeChild(child=>{child.emit("message",{at:"read"});child.emit("message",{done:true,read:"EPERM",write:"ok"});}),began=Date.now();
 expect(await probeConsentBlockedV1(root,{...mac,timeoutMilliseconds:20_000,start})).toMatchObject({state:"denied",cause:"denied",step:"read"});
 expect(Date.now()-began).toBeLessThan(3000);
});

test("a child that cannot start or ends without an answer proves nothing and is ok",async()=>{
 expect(await probeConsentBlockedV1(root,{...mac,start:(()=>{throw new Error("no fork");}) as never})).toEqual({state:"ok",folder:"Documents"});
 const {start}=fakeChild(child=>{child.emit("exit",1);});
 expect(await probeConsentBlockedV1(root,{...mac,timeoutMilliseconds:5000,start})).toEqual({state:"ok",folder:"Documents"});
 const failing=fakeChild(child=>{child.emit("error",new Error("spawn"));});
 expect(await probeConsentBlockedV1(root,{...mac,timeoutMilliseconds:5000,start:failing.start})).toEqual({state:"ok",folder:"Documents"});
});

test("a checkout that needs no consent is never touched",async()=>{
 let started=0;
 const start=(()=>{started++;throw new Error("never");}) as never;
 for(const row of corpus.unprotected)expect(await probeConsentBlockedV1(row.root,{platform:row.platform,home:corpus.home,start}),row.name).toEqual({state:"unprotected",folder:""});
 expect(started).toBe(0);
});

test("the bound is the schema's and an environment value of at least 50 ms replaces it",()=>{
 expect(consentBlockedWindowV1({})).toBe(CONSENT_BLOCKED_POLICY_V1.timeoutMilliseconds);
 expect(consentBlockedWindowV1({SEMIO_CONSENT_BLOCKED_MS:"250"})).toBe(250);
 expect(consentBlockedWindowV1({SEMIO_CONSENT_BLOCKED_MS:"10"})).toBe(CONSENT_BLOCKED_POLICY_V1.timeoutMilliseconds);
 expect(consentBlockedWindowV1({SEMIO_CONSENT_BLOCKED_MS:"soon"})).toBe(CONSENT_BLOCKED_POLICY_V1.timeoutMilliseconds);
});

test("a generation directory never names the binary, the stable public entry does: the next install must not ask again",()=>{
 for(const row of corpus.binary)expect(responsibleBinaryV1(row.executable,mac),row.name).toBe(row.expect);
 const generations=["a","b","c"].map(letter=>`${corpus.home}/.local/share/semio/repo/g/${letter.repeat(64).replace(/[^0-9a-f]/gu,"1")}/repo`);
 expect(new Set(generations.map(path=>responsibleBinaryV1(path,mac)))).toEqual(new Set([`${corpus.home}/.local/bin/repo`]));
 expect(responsibleBinaryV1("C:\\Users\\w\\AppData\\Local\\semio\\repo\\g\\x\\repo.exe",{platform:"win32",home:"C:\\Users\\w"})).toBe("C:\\Users\\w\\AppData\\Local\\semio\\repo\\g\\x\\repo.exe");
});

test("the binary macOS holds responsible is named, from the responsible pid; without an answer the launcher identity is named",async()=>{
 const base={...mac,environment:{}},entry=`${corpus.home}/.local/share/semio/repo/g/${"e".repeat(64)}/repo`;
 expect(await resolveResponsibleBinaryV1({...base,pid:10,responsible:async()=>7,executableOf:pid=>pid===7?"/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal":undefined})).toBe("/System/Applications/Utilities/Terminal.app/Contents/MacOS/Terminal");
 expect(await resolveResponsibleBinaryV1({...base,pid:10,responsible:async()=>7,executableOf:()=>entry})).toBe(`${corpus.home}/.local/bin/repo`);
 expect(await resolveResponsibleBinaryV1({...base,pid:10,responsible:async()=>undefined})).toBe(`${corpus.home}/.local/share/semio/launcher/bin/repo`);
 expect(await resolveResponsibleBinaryV1({platform:"linux",home:corpus.home,responsible:async()=>7,executableOf:()=>"/x"})).toBeUndefined();
});

test("the fault names the binary, the cause and the one step in English and German, and fits the schema",()=>{
 const ajv=new Ajv({strict:false}),valid=ajv.compile({...schema.definitions.Fault,definitions:schema.definitions});
 for(const row of corpus.fault){
  const fault=consentBlockedFaultV1(row.verdict as never,{root,binary:row.binary,door:row.door as never,identity:row.identity as never,now:()=>1234,timeoutMilliseconds:row.timeoutMilliseconds});
  expect({cause:fault.cause,step:fault.step,exit:fault.exit,identity:fault.identity,door:fault.door,binary:fault.binary,en:fault.en,de:fault.de,userStepEn:fault.userStep.en,userStepDe:fault.userStep.de},row.name).toEqual(row.expect as never);
  expect(valid(fault),`${row.name}: ${JSON.stringify(valid.errors)}`).toBe(true);
  expect(fault.en).toContain(row.binary);expect(fault.de).toContain(row.binary);
 }
 expect(()=>consentBlockedFaultV1({state:"ok",folder:"Documents"},{root,binary:"/b",door:"cli"})).toThrow();
});

test("the command line renders the fault as the typed consent refusal with exit status 4",()=>{
 const fault=consentBlockedFaultV1({state:"denied",folder:"Documents",cause:"denied",step:"read",place:`${root}/package.json`,error:"EPERM"},{root,binary:"/Users/worker/.local/bin/repo",door:"cli",now:()=>1});
 const error=refuseConsentBlockedV1(fault) as unknown as {code:string;key:string;values?:Record<string,unknown>};
 expect(error.code).toBe("consent");expect(error.key).toBe("build.resident.consent-blocked-denied");
});

test("a passing probe pins the identity of the binary with one stat, a refused door says whether that identity changed",async()=>{
 const home=mkdtempSync(join(tmpdir(),"consent-blocked-")),checkout=join(home,"Documents","semio"),binary=join(home,"repo-binary");
 try{
  mkdirSync(checkout,{recursive:true});writeFileSync(binary,"generation one");
  const hashed:string[]=[],digest=(path:string)=>{try{const size=readFileSync(path).length.toString(16).padStart(64,"0");hashed.push(path);return size;}catch{return undefined;}},options={platform:"darwin",home,environment:{},digest};
  const later=()=>Date.now()+CONSENT_BLOCKED_POLICY_V1.freshMilliseconds+1000,pass=async()=>({state:"ok",folder:"Documents"}) as never,block=async()=>({state:"denied",folder:"Documents",cause:"denied",step:"read",place:join(checkout,"package.json"),error:"EPERM"}) as never;
  expect((await gateConsentBlockedV1(checkout,{...options,door:"cli",binary,probe:pass})).fault).toBeUndefined();
  const pin=JSON.parse(readFileSync(join(accessDirectoryV1(checkout,{platform:"darwin",home,environment:{}}),CONSENT_BLOCKED_POLICY_V1.grantFile),"utf8"));
  expect(pin).toMatchObject({version:1,binary,root:checkout});expect(hashed).toEqual([binary]);
  await gateConsentBlockedV1(checkout,{...options,door:"cli",binary,probe:pass});
  expect(hashed,"an unchanged binary is not hashed again").toEqual([binary]);
  expect((await gateConsentBlockedV1(checkout,{...options,door:"cli",binary,probe:block,now:later})).fault?.identity).toBe("same");
  let asked=0;
  const counting=async()=>{asked++;return block();};
  expect((await gateConsentBlockedV1(checkout,{...options,door:"cli",binary,trustFreshGrant:true,probe:counting})).fault,"a recent pass is trusted when the door opts in and the child is not started").toBeUndefined();
  expect(asked).toBe(0);
  writeFileSync(binary,"generation two is another binary");
  expect((await gateConsentBlockedV1(checkout,{...options,door:"cli",binary,probe:counting})).fault,"a binary that changed is probed again at once").toMatchObject({identity:"changed"});
  expect(asked).toBe(1);
  expect(consentIdentityStateV1(checkout,binary,options)).toBe("changed");
  expect((await gateConsentBlockedV1(checkout,{...options,door:"service",binary,probe:block,now:later})).fault).toMatchObject({identity:"changed",door:"service",binary});
  expect(consentIdentityStateV1(checkout,join(home,"other"),options)).toBe("unknown");
  expect(await gateConsentBlockedV1("/Users/worker/semio",{...options,door:"cli",binary})).toEqual({verdict:{state:"unprotected",folder:""},fault:undefined});
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("a grant pin of an unreadable binary or of a missing file is written never",()=>{
 const home=mkdtempSync(join(tmpdir(),"consent-blocked-")),checkout=join(home,"Documents","semio");
 try{
  rememberConsentGrantV1(checkout,join(home,"missing"),{platform:"darwin",home,environment:{}});
  rememberConsentGrantV1(checkout,"",{platform:"darwin",home,environment:{}});
  expect(existsSync(join(accessDirectoryV1(checkout,{platform:"darwin",home,environment:{}}),CONSENT_BLOCKED_POLICY_V1.grantFile))).toBe(false);
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("the real child reads the file and writes below .cache of a readable checkout, leaves nothing behind and answers ok",async()=>{
 const home=mkdtempSync(join(tmpdir(),"consent-blocked-")),checkout=join(home,"Documents","semio");
 try{
  mkdirSync(checkout,{recursive:true});writeFileSync(join(checkout,"package.json"),"{}");
  expect(await probeConsentBlockedV1(checkout,{platform:"darwin",home,timeoutMilliseconds:20_000})).toEqual({state:"ok",folder:"Documents"});
  expect(readdirSync(join(checkout,".cache"))).toEqual([]);
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("the real child answers an ordinary permission as ok, because only EPERM is the consent",async()=>{
 const home=mkdtempSync(join(tmpdir(),"consent-blocked-")),checkout=join(home,"Documents","semio");
 try{
  mkdirSync(join(checkout,".cache"),{recursive:true});writeFileSync(join(checkout,"package.json"),"{}");chmodSync(join(checkout,".cache"),0o500);
  const verdict=await probeConsentBlockedV1(checkout,{platform:"darwin",home,timeoutMilliseconds:20_000});
  chmodSync(join(checkout,".cache"),0o700);
  expect(typeof process.getuid==="function"&&process.getuid()===0?"ok":verdict.state).toBe("ok");
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("every refusing verdict of the door is a schema-valid fault with the exit status 4, in the words of the listing probes",async()=>{
 const validate=new Ajv({strict:false}).compile(readySchema.definitions.ConsentBlocked);
 for(const row of corpus.gate){
  const result=await gateConsentBlockedV1("/Users/test/Documents/repo",{platform:"darwin",home:"/Users/test",door:"worker-stage",probe:async()=>({...row.verdict,folder:"Documents",place:"/Users/test/Documents/repo"}) as never});
  expect(result.fault,row.name).toMatchObject({fault:"consent-blocked",cause:row.verdict.cause,step:row.verdict.step,exit:4});
  expect(validate(result.fault),row.name).toBe(true);
 }
},60000);

test("a child held by a consent prompt is stopped at the deadline and the verdict is waiting",async()=>{
 const held=fakeChild(()=>undefined),result=await probeConsentBlockedV1("/Users/test/Documents/repo",{platform:"darwin",home:"/Users/test",timeoutMilliseconds:5,start:held.start});
 expect(result).toMatchObject({state:"waiting",cause:"timeout",step:"start"});
 expect(held.killed).toEqual(["SIGKILL"]);
});

test("protected roots are probed on every request and unprotected roots are not",async()=>{
 let calls=0;
 const probe=(async()=>{calls++;return{state:"ok",folder:"Documents"};}) as never,options={platform:"darwin",home:"/Users/test",door:"cli" as const,probe};
 await gateConsentBlockedV1("/Users/test/Documents/repo",options);
 await gateConsentBlockedV1("/Users/test/Documents/repo",options);
 await gateConsentBlockedV1("/Users/test/other",options);
 expect(calls).toBe(2);
},60000);

test("the messages the native door embeds are the shared catalog's, in both languages",()=>{
 const shared=catalog.messages as Record<string,unknown>,keys=Object.keys(nativeTexts.messages);
 expect(keys.length).toBe(6);
 for(const key of keys)expect(nativeTexts.messages[key as keyof typeof nativeTexts.messages],key).toEqual(shared[key] as never);
 expect(Object.keys(shared).filter(key=>key.startsWith("resident.consent-blocked-")).sort()).toEqual([...keys].sort());
});

test("the real child speaks only the messages of the schema: it announces read and write, then ends with the codes",async()=>{
 const {fork}=await import("node:child_process"),{fileURLToPath}=await import("node:url");
 const home=mkdtempSync(join(tmpdir(),"consent-blocked-")),checkout=join(home,"Documents","semio"),messages:unknown[]=[];
 try{
  mkdirSync(checkout,{recursive:true});writeFileSync(join(checkout,"package.json"),"{}");
  const child=fork(fileURLToPath(new URL("../../🔐️consent/🚧️blocked/🔎️child/🟨️.mjs",import.meta.url)),[checkout],{execPath:process.execPath,stdio:["ignore","ignore","ignore","ipc"]});
  child.on("message",message=>messages.push(message));
  await new Promise(done=>child.once("exit",done));
  const valid=new Ajv({strict:false}).compile({...schema.definitions.ChildMessage,definitions:schema.definitions});
  for(const message of messages)expect(valid(message),JSON.stringify(message)).toBe(true);
  expect(messages).toEqual([{at:"read"},{at:"write"},{done:true,read:"ok",write:"ok"}]);
  rmSync(join(checkout,"package.json"));
  const missing:unknown[]=[],again=fork(fileURLToPath(new URL("../../🔐️consent/🚧️blocked/🔎️child/🟨️.mjs",import.meta.url)),[checkout],{execPath:process.execPath,stdio:["ignore","ignore","ignore","ipc"]});
  again.on("message",message=>missing.push(message));
  await new Promise(done=>again.once("exit",done));
  expect(missing.at(-1)).toEqual({done:true,read:"ENOENT",write:"ok"});
 }finally{rmSync(home,{recursive:true,force:true});}
});
