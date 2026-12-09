/** ♻️ Contract: the verdict of a file on the live tree is reused for as long as the inputs it was measured on are unchanged, with no wall-clock expiry: a red verdict reused for the live tree never excuses a failure the stage causes (the failing tests are still compared per file), a verdict that depends on the load of the host (a timeout, a crash without a named test, a workspace-bound failure) is stored for the ledger but never reused, and the suite law files, whose verdict depends on the whole tree, are reused under the digest of the files the laws read.
 * @see ../../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {renderTypecheckResultV1} from "../../../../🔬️typecheck/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import {landBaselineHitV1,landBaselineScopeV1,landBaselineSplitV1,landBaselineV1,landBaselineVolatileV1,LAND_BASELINE_POLICY_V1,type LandBaselinePortV1,type LandBaselineStoredV1} from "../../🟦️.ts";
import {landTypecheckBaselineV1} from "../../🔬️typecheck/🟦️.ts";
import fixture from "./🔣️.json";

const here=import.meta.dir,python=testPythonV1(),NOW=1_800_000_000_000,DAY=86_400_000,TEST="lib/🧪️tests/🟦️.ts",LAW="lib/🧪️tests/⚖️law.ts";
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-reuse-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const scopeOf=(root:string)=>landBaselineScopeV1(root,fixture.scope.rule,{...LAND_BASELINE_POLICY_V1,scopeInputs:fixture.scope.inputs,scopeSkippedDirectories:fixture.scope.skipped,scopeSkippedPrefix:fixture.scope.prefix});
const build=(root:string)=>{for(const [file,text] of Object.entries(fixture.scope.tree))write(root,file,text);mkdirSync(join(root,"n/🧪️tests"),{recursive:true});symlinkSync(join(root,"m"),join(root,"link"),"dir");symlinkSync(join(root,"m/🟦️.ts"),join(root,"n/🧪️tests/linked.ts"));};
type Red=readonly string[]|null;
const portOf=(root:string,calls:string[][],answers:Record<string,Red>,extra:{scope?:()=>string|undefined;timedOut?:readonly string[];bound?:boolean}={})=>landBaselineV1({root,now:()=>NOW,...extra.scope?{scope:extra.scope}:{},tests:async request=>{calls.push([...request.files]);return {passed:request.files.every(file=>answers[file]===null),lines:[],failures:request.files.filter(file=>answers[file]!==null).map(file=>({file,names:answers[file]!,timedOut:extra.timedOut??[],...extra.bound===undefined?{}:{bound:extra.bound},detail:"d"}))};}});
const ask=(port:LandBaselinePortV1,files:string[],fresh:string[]=[])=>port({files,...fresh.length?{fresh}:{},language:"en"});

test("the reuse rules, the volatility rule and the scope digest agree with the independent Python reading, and no row is reused past a clock",scratch(async directory=>{
 const root=join(directory,"tree");build(root);
 expect(fixture.hits.map(row=>Boolean(landBaselineHitV1(row.rows.map((found):LandBaselineStoredV1=>({names:[],status:"failed",at:0,file:found.file,key:found.key,..."scope" in found?{scope:found.scope as string}:{},..."volatile" in found?{volatile:true as const}:{}})),row.file,row.key??undefined,{scoped:row.scoped,...row.digest===null?{}:{digest:row.digest}}))),"hits").toEqual(fixture.hits.map(row=>row.hit));
 expect(fixture.volatile.map(row=>landBaselineVolatileV1({names:row.names,timedOut:row.timedOut,bound:row.bound})),"volatile").toEqual(fixture.volatile.map(row=>row.volatile));
 const digest=scopeOf(root);
 expect(digest).toMatch(/^[0-9a-f]{64}$/u);
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify({fixture,directory:root}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual({hits:fixture.hits.map(row=>row.hit),volatile:fixture.volatile.map(row=>row.volatile),digest});
 expect(scopeOf(root)).toBe(digest);
 expect("failedMaximumAgeMs" in LAND_BASELINE_POLICY_V1||"passedMaximumAgeMs" in LAND_BASELINE_POLICY_V1||"typecheckMaximumAgeMs" in LAND_BASELINE_POLICY_V1).toBe(false);
}));

test("the scope digest moves exactly with the files the laws read: a route table, a test source, a new test source and the declared extra input, and with nothing else",scratch(async directory=>{
 for(const change of fixture.scope.changes){
  const root=join(directory,change.name.replace(/\W+/gu,"-"));build(root);
  const before=scopeOf(root);write(root,change.file,change.content);
  expect(scopeOf(root)!==before,change.name).toBe(change.moves);
 }
}));

test("a verdict is reused with no expiry for as long as the inputs of the file are unchanged, passed or failed, and measured again the moment they change",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[];write(root,TEST,"v1");
 const port=portOf(root,calls,{[TEST]:["boom"]}),cached=(row:Awaited<ReturnType<typeof ask>>)=>row[0]!.cached;
 expect(cached(await ask(port,[TEST]))).toBe(false);
 for(const days of [1,7,365])expect(cached(await landBaselineV1({root,now:()=>NOW+days*DAY,tests:async()=>{throw Error("must not run");}})({files:[TEST],language:"en"}))).toBe(true);
 expect(calls).toEqual([[TEST]]);
 write(root,TEST,"v2");expect(cached(await ask(port,[TEST]))).toBe(false);expect(calls.length).toBe(2);
 const green=portOf(root,calls,{[TEST]:null});write(root,TEST,"v3");
 expect(cached(await ask(green,[TEST]))).toBe(false);
 expect(cached(await landBaselineV1({root,now:()=>NOW+400*DAY,tests:async()=>{throw Error("must not run");}})({files:[TEST],language:"en"}))).toBe(true);
}));

test("a red verdict reused for the live tree never excuses a failure the stage causes: a new failing test, a failing test the live tree passes and a crash on a green file are refused",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[];write(root,TEST,"v1");write(root,"lib/🧪️tests/🟦️2.ts","v1");
 const answers:Record<string,Red>={[TEST]:["old"],"lib/🧪️tests/🟦️2.ts":null},port=portOf(root,calls,answers);
 await ask(port,[TEST,"lib/🧪️tests/🟦️2.ts"]);const measured=calls.length;
 const split=(failures:{file:string;names:string[]}[])=>landBaselineSplitV1({failures:failures.map(row=>({...row,detail:"d"})),port,language:"en"});
 const same=await split([{file:TEST,names:["old"]}]);expect(same.preexisting).toEqual([TEST]);expect(same.refused).toEqual([]);
 const more=await split([{file:TEST,names:["old","new"]}]);expect(more.refused.map(row=>[row.file,row.names])).toEqual([[TEST,["new"]]]);expect(more.preexisting).toEqual([]);
 const green=await split([{file:"lib/🧪️tests/🟦️2.ts",names:["old"]},{file:"lib/🧪️tests/🟦️2.ts",names:[]}]);expect(green.refused.length).toBe(2);
 expect(calls.length).toBe(measured);
}));

test("a verdict that depends on the host is stored for the ledger and measured again every time: every failing test timed out, a crash without a named test, a failure bound to the workspace",scratch(async directory=>{
 for(const [name,answer,extra] of [["timeouts",["slow"],{timedOut:["slow"]}],["crash",[],{}],["bound",["x"],{bound:true}]] as const){
  const root=join(directory,name),calls:string[][]=[];write(root,TEST,"v1");
  const port=portOf(root,calls,{[TEST]:answer},extra);
  await ask(port,[TEST]);const again=await ask(port,[TEST]);
  expect(again[0]!.cached,name).toBe(false);expect(calls.length,name).toBe(2);
  const stored=JSON.parse(readFileSync(join(root,".cache/f/land-baseline/live-reds.json"),"utf8")) as {reds:{file:string}[]};
  expect(stored.reds.map(row=>row.file),name).toEqual([TEST]);
 }
}));

test("the suite law files are reused under the digest of what the laws read: the same digest hits, another digest, no digest and a plain request for the file do not",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[][]=[];write(root,LAW,"law");write(root,TEST,"v1");
 let digest:string|undefined="d".repeat(64);
 const port=portOf(root,calls,{[LAW]:["law broke"],[TEST]:["boom"]},{scope:()=>digest});
 expect((await ask(port,[LAW,TEST],[LAW])).map(row=>row.cached)).toEqual([false,false]);
 expect((await ask(port,[LAW,TEST],[LAW])).map(row=>row.cached)).toEqual([true,true]);expect(calls).toEqual([[LAW,TEST]]);
 digest="e".repeat(64);expect((await ask(port,[LAW,TEST],[LAW])).map(row=>row.cached)).toEqual([false,true]);expect(calls).toEqual([[LAW,TEST],[LAW]]);
 digest=undefined;expect((await ask(port,[LAW],[LAW]))[0]!.cached).toBe(false);expect(calls.length).toBe(3);
 digest="e".repeat(64);expect((await ask(port,[LAW]))[0]!.cached).toBe(false);expect(calls.length).toBe(4);
 const bare=portOf(root,calls,{[LAW]:["law broke"]});await ask(bare,[LAW],[LAW]);await ask(bare,[LAW],[LAW]);expect(calls.length).toBe(6);
}));

test("the live type check of a file is reused with no expiry for as long as its inputs are unchanged",scratch(async directory=>{
 const root=join(directory,"live"),calls:string[]=[];
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",strict:true,noEmit:true,types:[]}}));write(root,"package.json","{}");write(root,"lib/a.ts","export const a:number=1;\n");
 const rows=[{line:1,column:1,checked:true,file:"lib/a.ts",code:"TS2322",message:"Type 'string' is not assignable to type 'number'."}];
 const run=async(request:{files:readonly string[];language:"en"|"de"})=>{calls.push(request.files.join(","));return {passed:false,lines:renderTypecheckResultV1({version:1,status:"failed",seconds:1,files:1,importers:0,truncated:false,errors:1,elsewhere:0,drift:[],diagnostics:rows} as never,request.language).split("\n")};};
 const at=(days:number)=>landTypecheckBaselineV1({root,run:run as never,now:()=>NOW+days*DAY});
 expect((await at(0)({files:["lib/a.ts"],language:"en"}))[0]!.cached).toBe(false);
 for(const days of [1,30,365])expect((await at(days)({files:["lib/a.ts"],language:"en"}))[0]!.cached).toBe(true);
 expect(calls).toEqual(["lib/a.ts"]);
 write(root,"lib/a.ts","export const a:number=2;\n");expect((await at(366)({files:["lib/a.ts"],language:"en"}))[0]!.cached).toBe(false);expect(calls.length).toBe(2);
 expect(existsSync(join(root,"tsconfig.json"))&&policy.gates.suiteLaw.tests.length>0).toBe(true);
}));
