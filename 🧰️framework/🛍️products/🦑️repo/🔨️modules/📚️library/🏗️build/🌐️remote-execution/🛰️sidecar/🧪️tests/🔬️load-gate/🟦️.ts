/** 🔬️ Contract: a role restarts into new code only when that code loads: the load check bundles the entry without running it and answers no refusal for intact code and a first line of refusal for a syntax error, a missing file or a missing named export, as the TypeScript compiler (an independent oracle) says; a due restart whose code does not load keeps serving the old code, says so once and restarts when the code loads again; the files only the launcher and the readiness role use never restart the scheduler or the cache. */
import {afterAll,expect,test} from "bun:test";
import {appendFileSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import ts from "typescript";
import {createSidecarClosureWatchV1} from "../../🧮️closure/🟦️.ts";
import {createSidecarRestartV1,remoteExecutionSidecarWatchV1,sidecarCodeLoadsV1,sidecarInertFragmentsV1,sidecarInertPathV1,sidecarRestartVerifiedV1} from "../../🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const world=(files:Readonly<Record<string,string>>)=>{const root=mkdtempSync(join(tmpdir(),"sidecar-load-"));scratch.push(root);for(const [name,text] of Object.entries(files)){const path=join(root,name);mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);}return root;};
const compilerFindsNoFault=(root:string):boolean=>{
 const program=ts.createProgram([join(root,"main.ts")],{noEmit:true,allowImportingTsExtensions:true,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,target:ts.ScriptTarget.ESNext,skipLibCheck:true,types:[],strict:false});
 return ts.getPreEmitDiagnostics(program).filter(row=>row.code!==2322&&row.code!==2352).length===0;
};

for(const item of vectors.cases)test(`the load check says ${item.loads?"it loads":"it does not load"}: ${item.id}`,async()=>{
 const root=world(item.files as Record<string,string>),verdict=await sidecarCodeLoadsV1(join(root,"main.ts"));
 expect(verdict===undefined,String(verdict)).toBe(item.loads);
 if(!item.id.includes("type-error"))expect(compilerFindsNoFault(root),"the TypeScript compiler agrees").toBe(item.loads);
 if(!item.loads)expect(verdict!.length).toBeGreaterThan(0);
});

test("the scheduler, the cache and the agent check their code before a restart, the other roles do not",()=>{
 for(const role of ["scheduler","cache","agent"])expect(sidecarRestartVerifiedV1(role),role).toBe(true);
 for(const role of ["graph","pool","ready","spool","health"])expect(sidecarRestartVerifiedV1(role),role).toBe(false);
});

const own={quietMilliseconds:90_000,maximumDeferralMilliseconds:600_000,graceMilliseconds:300_000,serveDeferralMilliseconds:3_600_000,minimumIntervalMilliseconds:0};
test("a due restart whose code does not load waits and says so once, and restarts at once when the code loads again",async()=>{
 const root=world({"main.ts":"export const run=1;\n","own/a.ts":"export const a=1;\n"}),watch=createSidecarClosureWatchV1([join(root,"main.ts")],[],root);
 writeFileSync(join(root,"main.ts"),'import {a} from "./own/a.ts";\nexport const run=a;\n');
 let clock=1_000_000,loads:string|undefined="Unexpected end of file",asked=0;const events:number[]=[],lines:string[]=[],start=clock;
 const restart=createSidecarRestartV1({role:"scheduler",watch,policy:{...own,foreign:{quietMilliseconds:1_800_000,maximumDeferralMilliseconds:7_200_000,minimumIntervalMilliseconds:0}},verify:async()=>{asked++;return loads;},begin:()=>events.push(clock-start),drain:()=>{},abort:()=>{},write:line=>lines.push(line),now:()=>clock,after:(_ms,run)=>{run();}});
 const step=async(ms:number)=>{clock+=ms;restart.tick();await Bun.sleep(5);restart.tick();};
 for(let index=0;index<8;index++)await step(30_000);
 expect(events,"nothing restarts into code that does not load").toEqual([]);expect(asked,"checked once per version of the code").toBe(1);
 expect(lines.filter(line=>/does not load|lässt sich aber noch nicht laden/u.test(line)).length).toBe(1);
 loads=undefined;appendFileSync(join(root,"main.ts"),"// fixed\n");
 for(let index=0;index<8&&events.length===0;index++)await step(30_000);
 expect(events.length,"restarts when the new version loads").toBe(1);expect(asked).toBe(2);
});

const SECOND=1000;
test("an edit of a file that only the launcher and the readiness role use never moves the closure of the scheduler or the cache, an edit of the role's own file does",()=>{
 for(const role of ["scheduler","cache"]){
  const inert=sidecarInertFragmentsV1(role);
  expect(inert.length,role).toBeGreaterThan(0);
  const root=world({"main.ts":'import {a} from "./🛰️sidecar/🚦️ready/a.ts";\nimport {b} from "./🛰️sidecar/🗓️scheduler/b.ts";\nexport const run=a+b;\n',"🛰️sidecar/🚦️ready/a.ts":"export const a=1;\n","🛰️sidecar/🗓️scheduler/b.ts":"export const b=1;\n"});
  const watch=createSidecarClosureWatchV1([join(root,"main.ts")],[],root,undefined,{exclude:path=>sidecarInertPathV1(inert,path)});
  const base=watch.closure().digest;
  appendFileSync(join(root,"🛰️sidecar/🚦️ready/a.ts"),"// inert\n");expect(watch.closure().digest,`${role}: an edit of the readiness code`).toBe(base);
  appendFileSync(join(root,"🛰️sidecar/🗓️scheduler/b.ts"),"// own\n");expect(watch.closure().digest,`${role}: an edit of the role's code`).not.toBe(base);
 }
 expect(SECOND).toBe(1000);
});

test("the real closure of the scheduler and of the cache holds no file of the readiness role",()=>{
 for(const role of ["scheduler","cache"] as const){
  const paths=[...remoteExecutionSidecarWatchV1(role).closure().files.keys()];
  expect(paths.filter(path=>/[\\/]🛰️sidecar[\\/]🚦️ready[\\/]/u.test(path)),role).toEqual([]);
  expect(paths.some(path=>/[\\/]🛰️sidecar[\\/]🧰️shared[\\/]/u.test(path)),`${role} still watches the shared sidecar code`).toBe(true);
 }
},60_000);
