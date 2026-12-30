/** 🩹️ Contract: a gate whose every red fails on the live tree too passes and names each of them, a failed gate always prints its non-excused reasons first, and a red the live tree does not share is refused with its reason at the front of the line (it survives the line cut), and a crash without a named test that passes on the live tree runs once more here, counted as green only when that run passes.
 * @see ../../🧬️schema/🔣️.json */
import {landEmptySuiteTablesV1} from "../../../🧪️tests/🗂️suite-tables/🟦️.ts";
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,resolve} from "node:path";
import policy from "../../../🔣️.json" with {type:"json"};
import {landArgumentsV1,landCheckoutV1,type LandPolicyV1} from "../../../🟦️.ts";
import type {LandTestOutcomeV1} from "../../../🔬️gates/🟦️.ts";
import {landRunV1,type LandFlowPortsV1} from "../../../🧭️flow/🟦️.ts";
import {landBaselineSplitV1,landBaselineV1,type LandBaselinePortV1,type LandBaselineRepeatV1} from "../../🟦️.ts";

const checkout=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();
const TEST="lib/🧪️tests/🟦️.ts";
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-retry-")),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{await run(directory);}finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const mini=(directory:string)=>{
 const root=join(directory,"live"),cache=join(directory,"cache"),stage=join(directory,"stage");
 mkdirSync(join(root,"locks"),{recursive:true});
 write(root,"tsconfig.json",JSON.stringify({compilerOptions:{target:"ESNext",module:"ESNext",moduleResolution:"bundler",strict:true,noEmit:true,skipLibCheck:true,allowImportingTsExtensions:true,types:[]}}));
 write(root,"package.json","{}");write(root,"landings.md","# landings\n");
 symlinkSync(resolve(checkout,"node_modules"),join(root,"node_modules"),"junction");
 const limits={...policy,areas:[{prefix:"lib",area:"derive",cadence:"closure"}],locks:{...policy.locks,root:"locks",waitMilliseconds:50,pollMilliseconds:1},landings:{...policy.landings,file:"../landings.md"},overlay:{...policy.overlay,roots:["lib"],rustRoots:[],rootFiles:["tsconfig.json","package.json"],links:["node_modules",...landEmptySuiteTablesV1(root)]}} as unknown as LandPolicyV1;
 write(root,"lib/a.ts","export const a=1;\n");write(root,TEST,"test one\n");
 return {root,limits,cache,stage};
};
const stub:LandFlowPortsV1={running:async()=>[],bench:async()=>({passed:true,lines:[]}),typecheck:async()=>({passed:true,lines:[]}),tests:async()=>({passed:true,lines:[]}),rust:async()=>({passed:true,lines:[]})};
const inSlot=()=>new Date(2026,10,27,12,3,0).getTime();
const crash=(detail:string):LandTestOutcomeV1=>({passed:false,lines:[],failures:[{file:TEST,names:[],detail}]});
const green:LandTestOutcomeV1={passed:true,lines:[]};
const land=async(overlayRuns:readonly LandTestOutcomeV1[],live:LandTestOutcomeV1)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-retry-g-")),env=mini(directory),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  landCheckoutV1(env.root,env.stage,["lib/a.ts"],{lane:"T1",title:"Test landing"},env.root,env.limits);write(join(env.stage,"tree"),"lib/a.ts","export const a=2;\n");
  let overlayCalls=0;
  const tests:NonNullable<LandFlowPortsV1["tests"]>=async request=>{if(!request.files.includes(TEST))return green;if(request.overlay===env.root)return live;return overlayRuns[Math.min(overlayCalls++,overlayRuns.length-1)]!;};
  const baseline=landBaselineV1({root:env.root,tests,now:()=>1_800_000_000_000}),notes:string[]=[];
  const result=await landRunV1(env.root,{mode:"check",directory:env.stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language:"en",environment:{} as NodeJS.ProcessEnv},{...stub,tests,baseline,notice:line=>notes.push(line),cacheDirectory:env.cache,now:inSlot},env.limits);
  const gate=result.gates.find(row=>row.id==="tests")!;
  return {result,gate,text:gate.detail.join("\n"),notes,overlayCalls};
 }finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};
const passing=(files:readonly string[]):ReadonlyMap<string,LandBaselineRepeatV1>=>new Map(files.map(file=>[file,{passed:true,names:[],detail:""}]));
const split=(live:"passed"|"failed",names:readonly string[],retry?:(files:readonly string[])=>Promise<ReadonlyMap<string,LandBaselineRepeatV1>>,language:"en"|"de"="en")=>{
 const port:LandBaselinePortV1=async request=>request.files.map(file=>({file,status:live,names:live==="failed"?[...names]:[],cached:true}));
 return landBaselineSplitV1({failures:[{file:TEST,names,detail:"d"}],port,language,...retry?{retry}:{}});
};

test("a nameless crash that passes on the live tree is run once more and counts as green only when that run passes",async()=>{
 const asked:(readonly string[])[]=[];
 const ok=await split("passed",[],async files=>{asked.push(files);return passing(files);});
 expect(asked).toEqual([[TEST]]);expect(ok.refused).toEqual([]);expect(ok.unsteady).toEqual([TEST]);expect(ok.warnings[0]).toContain("crashed once without a named test, passed on a second run here and passes on the live tree");
 const german=await split("passed",[],async files=>passing(files),"de");expect(german.warnings[0]).toContain("ist einmal ohne benannten Test abgestürzt");
 const again=await split("passed",[],async()=>new Map());expect(again.refused.map(row=>row.file)).toEqual([TEST]);expect(again.unsteady).toEqual([]);expect(again.suffix.get(TEST)).toContain("green on the live tree");
 const none=await split("passed",[]);expect(none.refused.length).toBe(1);
 const broken=await split("passed",[],async()=>{throw Error("lost");});expect(broken.refused.length).toBe(1);
});

test("a named failure that passes on a rerun is flaky; a crash the live tree shares is never retried",async()=>{
 const asked:(readonly string[])[]=[],retry=async(files:readonly string[])=>{asked.push(files);return passing(files);};
 const named=await split("passed",["n"],retry);expect(named.refused).toEqual([]);expect(named.unsteady).toEqual([TEST]);
 const shared=await split("failed",[],retry);expect(shared.preexisting).toEqual([TEST]);expect(shared.refused).toEqual([]);
 expect(asked).toEqual([[TEST]]);
});

test("a gate whose nameless crash passes on the second run lands with the flaky warning, one that crashes again is refused",scratch(async()=>{
 const flaky=await land([crash("boom"),green],green);
 expect(flaky.result.status,JSON.stringify(flaky.result.gates)).toBe("checked");expect(flaky.gate.status).toBe("passed");expect(flaky.text).toContain("counted as green");expect(flaky.overlayCalls).toBe(2);
 const real=await land([crash("boom")],green);
 expect(real.result.status).toBe("failed");expect(real.gate.status).toBe("failed");expect(real.text).toContain("green on the live tree: caused by this stage");expect(real.overlayCalls).toBe(2);
}));

test("the reason of a refused crash stands in front of its detail, so the line cut of the gate keeps it",scratch(async()=>{
 const long=await land([crash("x".repeat(2000))],green);
 const line=long.gate.detail.find(row=>row.includes(TEST))!;
 expect(line.length).toBeLessThanOrEqual(400);expect(line).toContain("failed without a named test: [green on the live tree: caused by this stage] [red again on its one repeat] xxx");
}));

const many=async(count:number,fresh:readonly number[],silent=false)=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-excused-")),env=mini(directory),saved=process.env.SEMIO_MACHINE_STATE_DIRECTORY;delete process.env.SEMIO_MACHINE_STATE_DIRECTORY;
 try{
  const names=Array.from({length:count},(_,index)=>`lib/n${index}/🧪️tests/🟦️.ts`);
  names.forEach((file,index)=>{write(env.root,`lib/n${index}/a.ts`,"export const a=1;\n");write(env.root,file,"test one\n");});
  landCheckoutV1(env.root,env.stage,names.map((_,index)=>`lib/n${index}/a.ts`),{lane:"T1",title:"Test landing"},env.root,env.limits);
  names.forEach((_,index)=>write(join(env.stage,"tree"),`lib/n${index}/a.ts`,"export const a=2;\n"));
  const shared=(file:string)=>!fresh.some(index=>names[index]===file),tests:NonNullable<LandFlowPortsV1["tests"]>=async request=>{
   const reds=request.files.filter(file=>names.includes(file)&&(request.overlay!==env.root||shared(file)));
   if(silent&&request.overlay!==env.root)return {passed:false,lines:[],failures:[]};
   return reds.length?{passed:false,lines:[],failures:reds.map(file=>({file,names:[],detail:"Cannot find module"}))}:green;
  };
  const baseline=landBaselineV1({root:env.root,tests,now:()=>1_800_000_000_000}),notes:string[]=[];
  const result=await landRunV1(env.root,{mode:"check",directory:env.stage,id:undefined,options:{...landArgumentsV1(["x"]),lane:"T1",title:"Test landing",wave:"Wave T",outage:true},language:"en",environment:{} as NodeJS.ProcessEnv},{...stub,tests,baseline,notice:line=>notes.push(line),cacheDirectory:env.cache,now:inSlot},env.limits);
  const gate=result.gates.find(row=>row.id==="tests")!;
  return {result,gate,names,notes};
 }finally{if(saved!==undefined)process.env.SEMIO_MACHINE_STATE_DIRECTORY=saved;rmSync(directory,{recursive:true,force:true});}
};

test("a gate whose every red fails on the live tree too passes and names each excused red (the shape of the B210917 log: twenty-four nameless crashes, all live reds)",scratch(async()=>{
 const run=await many(24,[]);
 expect(run.gate.status,JSON.stringify(run.gate.detail)).toBe("passed");expect(run.result.status).toBe("checked");
 for(const file of run.names)expect(run.notes.some(line=>line.includes(file)&&line.includes("fails on the live tree too")),file).toBe(true);
}));

test("a failed gate prints its non-excused reason before twenty-three excused lines, so the line cut keeps it",scratch(async()=>{
 const run=await many(24,[23]);
 expect(run.gate.status).toBe("failed");expect(run.result.status).toBe("failed");
 expect(run.gate.detail.length).toBeLessThanOrEqual(20);expect(run.gate.detail[0]).toContain(run.names[23]!);expect(run.gate.detail[0]).not.toContain("fails on the live tree too");
 expect(run.gate.detail.some(line=>line.includes("fails on the live tree too"))).toBe(true);
}));

test("a gate that failed without any failing test file still prints a reason line",scratch(async()=>{
 const run=await many(2,[],true);
 expect(run.gate.status).toBe("failed");expect(run.gate.detail[0]).toContain("no test file reported a failure");
}));
