/** ⏹️ Law: the cheap checks of a landing run to their end and a failed one starts no slow gate; a slow gate with a certain failure cancels the running ones and starts no other; unverified, live-red, unnamed and faulted reds stop nothing; a cancellation by the user stays one.
 * @see ../../🔬️gates/🟦️.ts
 * @see ../../🔬️gates/🔀️order/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunGatesV1,landTestFilesV1,type LandGatePortsV1,type LandGateRowV1} from "../../🔬️gates/🟦️.ts";
import {landTextV1,type LandLanguageV1} from "../../📖️texts/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

type Case=(typeof fixture)["cases"][number];
type Slow="typecheck"|"rust"|"tests";
const TEST="lib/🧪️tests/🟦️.ts";
const run=async(row:Case,language:LandLanguageV1="en",remote?:LandGatePortsV1["remote"])=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-early-stop-")),notices:string[]=[],started:string[]=[],cancel=new AbortController(),done=new Set<string>(),waiting=new Map<number,()=>void>();
 const cheap:readonly string[]=row.cheap,source=(cheap.includes("dangling-imports")?"import \"./missing.ts\";\n":"")+(cheap.includes("debug-lines")?"debugger;\n":"")+"export const a=1;\n";
 const files={"lib/a.ts":source,"crate/src/lib.rs":"pub fn a(){}\n","crate/Cargo.toml":"[package]\nname=\"probe\"\nversion=\"0.0.0\"\nedition=\"2021\"\n","Cargo.toml":"[workspace]\nmembers=[\"crate\"]\n",[TEST]:""};
 const written=["lib/a.ts","crate/src/lib.rs"],changeset:LandChangesetV1={stage:{version:1,id:"stop",lane:"T1",title:"stop",bases:{},deletes:[]},entries:written.map(path=>({path,op:"write",base:null,after:"1".repeat(64),area:"none"})),bytes:new Map(written.map(path=>[path,new TextEncoder().encode(files[path as keyof typeof files])]))};
 const advance=()=>{const open=Object.entries(row.gates).filter(([id])=>!done.has(id)).map(([,gate])=>gate.step);if(open.length)waiting.get(Math.min(...open))?.();};
 const turn=async(id:Slow,signal:AbortSignal|undefined):Promise<"own"|"cancelled">=>{
  started.push(id);
  const own=Promise.withResolvers<"own"|"cancelled">();
  waiting.set(row.gates[id].step,()=>setTimeout(()=>own.resolve("own"),20));
  signal?.addEventListener("abort",()=>own.resolve("cancelled"),{once:true});
  if(signal?.aborted)own.resolve("cancelled");
  advance();
  return own.promise;
 };
 const red={file:TEST,names:["x"],detail:"x"};
 try{
  for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(scratch,path)),{recursive:true});writeFileSync(join(scratch,path),text);}
  const ports:LandGatePortsV1={
   typecheck:async(_overlay,_paths,_language,signal)=>{
    if(await turn("typecheck",signal)==="cancelled")throw Object.assign(Error("aborted"),{name:"AbortError"});
    if(row.cancel==="typecheck"){cancel.abort();throw Error("stopped");}
    const {ends}=row.gates.typecheck;
    if(ends==="thrown")throw Error("the compiler broke");
    if(ends==="unverified")throw Object.assign(Error("out of time"),{code:"timeout"});
    return {passed:ends==="passed",lines:["lib/a.ts: TS2322"],...ends==="caused"?{blame:["lib/a.ts"]}:{}};
   },
   rust:async({signal})=>{
    if(await turn("rust",signal)==="cancelled")return {passed:false,lines:["cargo: stopped"]};
    const {ends}=row.gates.rust;
    if(ends==="thrown")throw Error("cargo broke");
    return {passed:ends==="passed",lines:["crate: E0308"],...ends==="caused"?{blame:["crate/src/lib.rs"]}:{},...ends==="unverified"?{unverified:true}:{}};
   },
   affected:async()=>[TEST],
   tests:async({signal})=>{
    if(await turn("tests",signal)==="cancelled")return {passed:false,lines:["tests: stopped"]};
    const {ends}=row.gates.tests;
    return ends==="caused"?{passed:false,lines:["red"],failures:[red]}:{passed:true,lines:[],...ends==="live-red"?{liveRed:true}:{}};
   },
   workspace:async()=>({status:0,output:"{}"}),
   availableMegabytes:()=>{const {reserveMegabytes,megabytes}=readLandPolicyV1().gates.sideBySide;return "tight" in row&&row.tight?reserveMegabytes+megabytes.typecheck+megabytes.rust+1:1e7;},
   bench:async()=>({passed:true,lines:[]}),signal:cancel.signal,now:()=>0,...remote?{remote}:{},
   notice:line=>{notices.push(line);const id=/^(typecheck|rust|tests): (?:passed|FAILED|NOT VERIFIED|skipped|bestanden|FEHLGESCHLAGEN|NICHT|übersprungen)/u.exec(line)?.[1];if(id!==undefined){done.add(id);advance();}}
  };
  const policy=readLandPolicyV1(),limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],gates:{...policy.gates,affected:true}} as unknown as LandPolicyV1;
  let rows:readonly LandGateRowV1[]=[],refused:string|undefined;
  try{rows=await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language,bench:true},ports,limits);}catch(error){refused=(error as {code?:string}).code;}
  const result=refused??(rows.some(found=>found.status==="failed")?"failed":rows.some(found=>found.status==="unverified")?"retry-later":"passed");
  return {rows,started,notices,result};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};

test("the fixture follows its schema and the independent oracle agrees with it",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

test("a faulted check settles nothing",async()=>{
 const {landGateEndsLandingV1}=await import("../../🔬️gates/🔀️order/🟦️.ts");
 for(const entry of fixture.ends)expect(landGateEndsLandingV1(entry.row as Pick<LandGateRowV1,"id"|"status"|"verdict"|"blame">,entry.thrown)).toBe(entry.expected);
});

for(const row of fixture.cases)test(row.name,async()=>{
 const {rows,started,result,notices}=await run(row),expected=row.expected;
 expect(result).toBe(expected.result);
 if(!("rows" in expected))return;
 expect<unknown>(Object.fromEntries(rows.map(found=>[found.id,found.status]))).toEqual(expected.rows);
 expect([...started].sort()).toEqual([...expected.started!].sort());
 for(const [id,reason] of Object.entries(expected.reasons as Record<string,{kind:string;gates:string[]}>))expect(rows.find(found=>found.id===id)!.detail[0]).toBe(landTextV1("en",reason.kind==="cancelled"?"skip.cancelled":"skip.not-run",{gates:reason.gates.join(", ")}));
 const ended=Object.values(expected.reasons as Record<string,{gates:string[]}>)[0];
 if(ended!==undefined)expect(notices.at(-1)!.startsWith("The landing ended early because "+ended.gates.join(", ")+" failed")).toBe(true);
 else expect(notices.join("\n")).not.toContain("ended early");
},60_000);

test("the reasons and the closing line speak German too, and a cancelled gate still says what it had found",async()=>{
 const {rows,notices}=await run(fixture.cases.find(row=>row.name.startsWith("a certain typecheck failure"))!,"de");
 expect(rows.find(row=>row.id==="rust")!.detail).toEqual(["abgebrochen: zuerst fehlgeschlagen: typecheck","cargo: stopped"]);
 expect(rows.find(row=>row.id==="tests")!.detail).toEqual(["nicht ausgeführt: zuerst fehlgeschlagen: typecheck"]);
 expect(notices).toContain("  cargo: stopped");
 expect(notices.at(-1)).toBe("Die Landung endete vorzeitig, weil typecheck fehlschlug; nicht ausgeführt oder abgebrochen: rust, suite-law, tests, bench".replace("suite-law, ",""));
},60_000);

test("a pending fleet request is cancelled by a certain failure and not sent after a cheap one",async()=>{
 const asked:string[]=[],cancelled:string[]=[];
 const remote:LandGatePortsV1["remote"]=({gate,signal})=>{
  asked.push(gate.kind);
  if(gate.kind==="typecheck")return Promise.resolve({kind:"unavailable",reason:"no-idle-worker",detail:""});
  return new Promise(accept=>signal!.addEventListener("abort",()=>{cancelled.push(gate.kind);accept({kind:"unavailable",reason:"cancelled",detail:""});},{once:true}));
 };
 const named=(start:string)=>fixture.cases.find(row=>row.name.startsWith(start))!;
 const stopped=await run(named("a certain typecheck failure"),"en",remote);
 expect(cancelled).toEqual(["tests"]);
 expect(stopped.started).not.toContain("tests");
 asked.length=0;
 await run(named("one cheap failure"),"en",remote);
 expect(asked).toEqual([]);
},60_000);

test("a test run that was stopped before its files ran never reads as passed",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-early-stop-")),stop=new AbortController();stop.abort();
 try{expect((await landTestFilesV1({overlay:scratch,files:[TEST],signal:stop.signal,language:"en"},{run:async()=>0})).passed).toBe(false);}
 finally{rmSync(scratch,{recursive:true,force:true});}
});

test("test files the stage changes run first and none is left out",async()=>{
 const {landTestOrderV1}=await import("../../🔬️gates/🔀️order/🟦️.ts");
 for(const row of fixture.order)expect(landTestOrderV1(row.files,new Set(row.first))).toEqual(row.expected);
 const scratch=mkdtempSync(join(tmpdir(),"semio-early-stop-")),ran:string[][]=[];
 try{
  const files={"lib/a.ts":"export const a=1;\n",[TEST]:"","zzz/🧪️tests/🟦️.ts":"import {test} from \"bun:test\";\ntest(\"z\",()=>{});\n"},written=["lib/a.ts","zzz/🧪️tests/🟦️.ts"] as const;
  for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(scratch,path)),{recursive:true});writeFileSync(join(scratch,path),text);}
  const changeset:LandChangesetV1={stage:{version:1,id:"order",lane:"T1",title:"order",bases:{},deletes:[]},entries:written.map(path=>({path,op:"write",base:null,after:"1".repeat(64),area:"none"})),bytes:new Map(written.map(path=>[path,new TextEncoder().encode(files[path])]))};
  const policy=readLandPolicyV1();
  await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language:"en",bench:false},{typecheck:async()=>({passed:true,lines:[]}),tests:async request=>{ran.push([...request.files]);return {passed:true,lines:[]};},notice:()=>{},now:()=>0},{...policy,gates:{...policy.gates,affected:false}});
  expect(ran.find(list=>list.includes(TEST))).toEqual(["zzz/🧪️tests/🟦️.ts",TEST]);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},60_000);

test("a comparison with the live tree that a certain failure cancels keeps what the gate had found",async()=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-early-stop-")),comparing=Promise.withResolvers<void>();
 try{
  const files={"lib/a.ts":"export const a=1;\n",[TEST]:""};
  for(const [path,text] of Object.entries(files)){mkdirSync(dirname(join(scratch,path)),{recursive:true});writeFileSync(join(scratch,path),text);}
  const changeset:LandChangesetV1={stage:{version:1,id:"live",lane:"T1",title:"live",bases:{},deletes:[]},entries:[{path:"lib/a.ts",op:"write",base:null,after:"1".repeat(64),area:"none"}],bytes:new Map([["lib/a.ts",new TextEncoder().encode(files["lib/a.ts"])]])};
  const policy=readLandPolicyV1();
  const rows=await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:join(scratch,"cache"),changeset,language:"en",bench:false},{
   typecheck:async()=>{await comparing.promise;return {passed:false,lines:["lib/a.ts: TS2322"],blame:["lib/a.ts"]};},
   tests:async()=>({passed:false,lines:["red"],failures:[{file:TEST,names:["x"],detail:"x"}]}),
   baseline:request=>new Promise((_accept,refuse)=>{request.signal!.addEventListener("abort",()=>refuse(Error("stopped")),{once:true});comparing.resolve();}),
   availableMegabytes:()=>1e7,notice:()=>{},now:()=>0},{...policy,gates:{...policy.gates,affected:false}});
  const tests=rows.find(row=>row.id==="tests")!;
  expect(tests.status).toBe("skipped");
  expect(tests.detail[0]).toBe("cancelled: typecheck failed first");
  expect(tests.detail.join("\n")).toContain(TEST);
 }finally{rmSync(scratch,{recursive:true,force:true});}
},60_000);
