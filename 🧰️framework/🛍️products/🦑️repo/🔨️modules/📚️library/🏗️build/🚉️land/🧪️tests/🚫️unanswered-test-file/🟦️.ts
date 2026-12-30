/** 🚫️ Contract: a test file the `repo test-file` command answered with no result (it refused to route the file, or crashed) is a red like any other. The tests gate judges it against the live tree: a file the stage does not touch is excused when the live tree is red the same way, a file the stage touches never is, a red whose live measurement did not complete is an unverified gate (retried later, never refused as the stage's and never a pass), and every failing file is named with its reason in the summary, in both languages. A language-agnostic table and an independent Python model give the same verdicts.
 * @see ../../🔬️gates/🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../🟦️.ts";
import {landBaselineV1} from "../../📒️baseline/🟦️.ts";
import {landTestFilesV1,landUnansweredRowsV1,type LandTestOutcomeV1} from "../../🔬️gates/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../🧭️flow/🟦️.ts";
import {testFileTextV1,type TestFileLanguageV1} from "../../../🔬️test-file/📖️texts/🟦️.ts";
import fixture from "./🔣️.json";

type Kind="passed"|"named"|"refused"|"crashed"|"lost"|"silent-3"|"silent-0";
type Row=Readonly<{name:string;language:TestFileLanguageV1;touched:boolean;overlay:Kind;live:Kind}>;
type Verdict=Readonly<{gate:"passed"|"failed"|"unverified";liveAsked:boolean;why:string|null;contains:readonly string[]}>;
const here=import.meta.dir,python=testPythonV1(),TEST="lib/🧪️tests/🟦️.ts",NOW=1_800_000_000_000;
const checkout=(()=>{let directory=here;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-unanswered-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules"]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts","export const a=1;\n");write(root,"lib/🧪️tests/🟦️.ts","test one\n");
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],affected:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const request=(stage:string,language:TestFileLanguageV1)=>({mode:"check" as const,directory:stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language,environment:{} as NodeJS.ProcessEnv});
const inSlot=()=>new Date(2026,10,27,12,3,0).getTime();

type Command=NonNullable<Parameters<typeof landTestFilesV1>[1]>["run"];
const command=(kind:Kind,language:TestFileLanguageV1,asked:string[]):Command=>(async(_root:string,args:readonly string[],_environment:NodeJS.ProcessEnv,out:(line:string)=>void,ports:{notice?:(line:string)=>void})=>{
 const file=args.at(-1)!;asked.push(file);
 if((policy.gates.suiteLaw.tests as readonly string[]).includes(file)){out(JSON.stringify({version:1,status:"passed",files:[{file,status:"passed"}]}));return 0;}
 if(kind==="lost")throw Error("worker lost");
 if(kind==="refused"){ports.notice?.(testFileTextV1(language,"runner.undeclared",{file,table:"table.json",imported:"none",owner:"nobody"}));return 2;}
 if(kind==="crashed"){ports.notice?.("boom: the command stopped");return 1;}
 if(kind==="silent-3"||kind==="silent-0"){out("boom: {\"files\":");return Number(kind.slice(-1));}
 const failed=kind==="named";
 out(JSON.stringify({version:1,status:failed?"failed":"passed",files:[{file,status:failed?"failed":"passed",...failed?{tail:"(fail) one test [3ms]"}:{}}]}));
 return failed?1:0;
}) as unknown as Command;

const land=async(row:Row)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-unanswered-run-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  const env=mini(directory),overlayAsked:string[]=[],liveAsked:string[]=[];
  for(const [file,content] of Object.entries({"lib/a.ts":"export const a=2;\n",...row.touched?{[TEST]:"test two\n"}:{}})){landCheckoutV1(env.root,env.stage,[file],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),file,content);}
  const tests=(input:Parameters<typeof landTestFilesV1>[0]):Promise<LandTestOutcomeV1>=>landTestFilesV1(input,{run:input.overlay===env.root?command(row.live,row.language,liveAsked):command(row.overlay,row.language,overlayAsked)});
  const baseline=landBaselineV1({root:env.root,tests,now:()=>NOW}),result=await landRunV1(env.root,request(env.stage,row.language),{...stub,tests,baseline,cacheDirectory:env.cache,now:inSlot},env.limits),gate=result.gates.find(found=>found.id==="tests")!;
  return {gate,text:gate.detail.join("\n"),liveAsked:liveAsked.includes(TEST),overlayAsked};
 }finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};

test("the independent Python model gives the verdicts of the table",()=>{
 expect(python,"python3 is required for the independent model").toBeTruthy();
 const run=spawnSync(python!,["-I",join(here,"🐍️.py")],{input:JSON.stringify({rows:fixture.rows}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 expect(JSON.parse(run.stdout)).toEqual(fixture.expected);
});

test("every row of the table: the gate judges an unanswered test file like any red, against the live tree, and names every failing file",async()=>{
 for(const [at,row] of (fixture.rows as unknown as readonly Row[]).entries()){
  const expected=fixture.expected[at] as unknown as Verdict,actual=await land(row);
  expect(actual.gate.status,row.name).toBe(expected.gate);
  expect(actual.liveAsked,row.name).toBe(expected.liveAsked);
  for(const part of expected.contains)expect(actual.text,row.name).toContain(part);
  if(expected.gate!=="passed")expect(actual.text,row.name).toContain(TEST);
  if(row.overlay!=="passed")expect(actual.overlayAsked,row.name).toContain(TEST);
 }
},180_000);

test("a command that printed no result document yields one typed failure that names the exit and the last lines it printed",()=>{
 const refused=landUnansweredRowsV1("a.ts",2,["[budget] x","No rule of t gives a.ts a runner"]);
 expect(refused.failures).toEqual([{file:"a.ts",names:[],detail:"refused [budget] x | No rule of t gives a.ts a runner",bound:false}]);
 expect(refused.lines).toEqual(["a.ts: refused [budget] x | No rule of t gives a.ts a runner"]);
 const crashed=landUnansweredRowsV1("a.ts",1,Array.from({length:9},(_,at)=>"line "+at));
 expect(crashed.failures[0]!.detail).toBe("failed line 3 | line 4 | line 5 | line 6 | line 7 | line 8");
 expect(landUnansweredRowsV1("a.ts",2,[]).failures[0]!.detail).toBe("refused ");
});

test("landTestFilesV1 returns the refused file as a failure of its own instead of a bare red without a file",scratch(async directory=>{
 const asked:string[]=[],outcome=await landTestFilesV1({overlay:directory,files:["a.ts","b.ts"]},{run:command("refused","en",asked)});
 expect(asked).toEqual(["a.ts","b.ts"]);expect(outcome.passed).toBe(false);
 expect(outcome.failures?.map(row=>row.file)).toEqual(["a.ts","b.ts"]);expect(outcome.lines.join("\n")).toContain("No rule of table.json gives a.ts a runner");
}));

test("a red tests gate without any typed failure still prints a reason line, in both languages",scratch(async directory=>{
 for(const language of ["en","de"] as const){
  const env=mini(join(directory,language));landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");
  const silent=await landRunV1(env.root,request(env.stage,language),{...stub,tests:async()=>({passed:false,lines:[],failures:[]}),cacheDirectory:env.cache,now:inSlot},env.limits),gate=silent.gates.find(found=>found.id==="tests")!;
  expect(gate.status).toBe("failed");expect(gate.detail.length).toBeGreaterThan(0);expect(gate.detail.join("\n")).toContain(language==="en"?"no test file reported a failure":"keine Testdatei meldete einen Fehler");
  const said=await landRunV1(env.root,request(env.stage,language),{...stub,tests:async()=>({passed:false,lines:["tests died: out of memory"],failures:[]}),cacheDirectory:env.cache,now:inSlot},env.limits);
  expect(said.gates.find(found=>found.id==="tests")!.detail).toEqual(["tests died: out of memory"]);
 }
}));
