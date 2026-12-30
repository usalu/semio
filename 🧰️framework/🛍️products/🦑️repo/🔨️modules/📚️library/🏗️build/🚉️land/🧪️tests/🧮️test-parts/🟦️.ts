/** 🧮️ Law: a landing runs every declared test and the nearest affected ones up to the limit, both in parts with their own request and verdict; what did not run is in the gate row, the summary and a list; a part that did not run or a selection that cannot be made leaves the gate unverified, never passed; the recheck watches exactly what ran.
 * @see ../../🧮️test-parts/🟦️.ts @see ../../🔬️gates/🟦️.ts */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {readLandPolicyV1,type LandChangesetV1,type LandPolicyV1} from "../../🟦️.ts";
import {landRunGatesV1,type LandGatePortsV1,type LandTestOutcomeV1} from "../../🔬️gates/🟦️.ts";
import {renderLandGatesV1} from "../../⌨️command/🟦️.ts";
import {landChangesetInputsV1} from "../../🔁️recheck/🟦️.ts";
import {readTestFilePolicyV1} from "../../../🔬️test-file/🟦️.ts";
import {selectAffectedTestsV1} from "../../../🔬️test-file/🎯️affected/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

const named=(prefix:string,count:number)=>Array.from({length:count},(_,at)=>prefix+String(at).padStart(4,"0")+"/🧪️tests/🟦️.ts");
const TEST='import {test} from "bun:test";\ntest("x",()=>{});\n';

test("the fixture follows its schema and the independent oracle agrees with it",()=>{
 expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true);
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect([oracle.status,oracle.stderr]).toEqual([0,""]);
});

for(const row of fixture.rows)test("the plan: "+row.name,async()=>{
 const {landTestPlanV1}=await import("../../🧮️test-parts/🟦️.ts"),declared=named("d",row.declared),ranked=[...declared.slice(0,row.shared),...named("a",row.affected-row.shared)];
 const plan=landTestPlanV1(declared,ranked,fixture.limit,fixture.size);
 expect((await import("../../🧮️test-parts/🟦️.ts")).landHubTestsV1(declared,plan,fixture.size).size).toBe(row.hub);
 expect(plan.parts.map(part=>part.length)).toEqual(row.parts);
 expect(plan.run.slice(0,row.declared)).toEqual(declared);
 expect(plan.omitted).toEqual(ranked.filter(file=>!declared.includes(file)).slice(fixture.limit));
 expect(plan.omitted).toHaveLength(row.omitted);
 expect(readTestFilePolicyV1().affected.maximumTests).toBe(fixture.limit);
});

type Run=Readonly<{declared:number;affected:number|"refused";tests?:(files:readonly string[],part:number)=>Promise<LandTestOutcomeV1>|LandTestOutcomeV1;ports?:LandGatePortsV1;language?:"en"|"de"}>;
const landing=async(run:Run)=>{
 const scratch=mkdtempSync(join(tmpdir(),"semio-test-parts-")),parts:string[][]=[],notices:string[]=[];
 try{
  const written=named("d",run.declared);
  for(const [path,text] of [["lib/a.ts","export const a=1;\n"],...written.map(path=>[path,TEST])] as const){mkdirSync(dirname(join(scratch,path)),{recursive:true});writeFileSync(join(scratch,path),text);}
  const paths=["lib/a.ts",...written],changeset:LandChangesetV1={stage:{version:1,id:"parts",lane:"T1",title:"parts",bases:{},deletes:[]},entries:paths.map(path=>({path,op:"write",base:null,after:"1".repeat(64),area:"none"})),bytes:new Map(paths.map(path=>[path,new TextEncoder().encode(path==="lib/a.ts"?"export const a=1;\n":TEST)]))};
  const policy=readLandPolicyV1(),limits={...policy,gates:{...policy.gates,affected:true}} as LandPolicyV1,cache=join(scratch,"cache");
  const rows=await landRunGatesV1({root:scratch,overlay:scratch,cacheDirectory:cache,changeset,language:run.language??"en",bench:false},{typecheck:async()=>({passed:true,lines:[]}),affected:async()=>{if(run.affected==="refused")throw Error("a suite table is unreadable\nmore");return named("a",run.affected);},
   tests:async request=>{if((policy.gates.suiteLaw.tests as readonly string[]).includes(request.files[0]!))return {passed:true,lines:[]};parts.push([...request.files]);return await run.tests?.(request.files,parts.length)??{passed:true,lines:[]};},notice:line=>{notices.push(line);},now:()=>0,availableMegabytes:()=>1e7,...run.ports},limits);
  const row=rows.find(found=>found.id==="tests")!,list=row.omitted===undefined?[]:readFileSync(row.omitted.list,"utf8").trim().split("\n");
  const inputs=run.affected==="refused"?{}:await landChangesetInputsV1(scratch,changeset,cache,limits,scratch,named("a",run.affected),false,{},run.ports?.stages);
  const nobody=row.unplaced===undefined?[]:readFileSync(row.unplaced.list,"utf8").trim().split("\n");
  return {row,rows,parts,notices,list,nobody,watched:Object.keys(inputs).filter(key=>key.startsWith("test:")).map(key=>key.slice(5))};
 }finally{rmSync(scratch,{recursive:true,force:true});}
};

/** A fleet of workers that takes the test parts `takes` says (counted as they are asked) and has no idle worker for the others; what it ran is collected. */
const fleet=(takes:(part:number)=>boolean)=>{
 const ran:string[]=[];let asked=0;
 const remote:NonNullable<LandGatePortsV1["remote"]>=async({gate})=>{
  if(gate.kind!=="tests"||(readLandPolicyV1().gates.suiteLaw.tests as readonly string[]).includes(gate.paths[0]!))return {kind:"unavailable",reason:"no-idle-worker",detail:"busy"};
  if(!takes(++asked))return {kind:"unavailable",reason:"no-idle-worker",detail:"busy"};
  ran.push(...gate.paths);return {kind:"verdict",passed:true,seconds:1,worker:"w"+asked,lines:[]};
 };
 return {remote,ran,asked:()=>asked};
};
const all5a8=()=>[...named("d",90),...named("a",64)].sort();

test("the landing of 5a8 without a worker: the ninety declared tests run here and nothing else; the rest is named by why, in the row, the summary and two lists",async()=>{
 for(const [language,limit,worker] of [["en","3015 affected tests not run (limit)","64 affected tests not run (no worker)"],["de","3015 betroffene Tests nicht ausgeführt (Grenze)","64 betroffene Tests nicht ausgeführt (kein Worker)"]] as const){
  const {row,rows,parts,list,nobody,watched,notices}=await landing({declared:90,affected:3079,language});
  expect([...parts.flat()].sort()).toEqual(named("d",90));
  expect(row.status).toBe("passed");
  expect([row.omitted!.count,row.unplaced!.count]).toEqual([3015,64]);
  expect(list).toEqual(named("a",3079).slice(64));
  expect(nobody).toEqual(named("a",64));
  for(const words of [limit,worker]){
   expect(row.detail.join("\n")).toContain(words);
   expect(notices.join("\n")).toContain(words);
   expect(renderLandGatesV1({gates:rows} as never,language).join("\n")).toContain(words);
  }
  expect([...watched].sort()).toEqual(all5a8());
 }
},120000);

test("a fleet that takes every part runs all 154 files and this machine none; every part is asked before any answered",async()=>{
 let asked=0,first=-1;const every=fleet(()=>true),{row,parts,notices}=await landing({declared:90,affected:3079,ports:{remote:async request=>{if(request.gate.kind==="tests")asked++;await Bun.sleep(20);if(first<0)first=asked;return every.remote(request);}}});
 expect(parts).toEqual([]);
 expect([...every.ran].sort()).toEqual(all5a8());
 expect(first).toBeGreaterThanOrEqual(7);
 expect(row.status).toBe("passed");
 expect([row.omitted!.count,row.unplaced]).toEqual([3015,undefined]);
 expect(notices).toContain("tests: 7 of 7 parts done, 154 of 154 files");
 expect(notices.some(line=>line.includes("parts done")&&line.includes("s left"))).toBe(true);
},120000);

test("a fleet that takes the first three parts leaves this machine only the declared files of the others; its affected ones are named as not run for no worker",async()=>{
 const some=fleet(part=>part<=3),{row,parts,nobody}=await landing({declared:90,affected:3079,ports:{remote:some.remote}});
 expect([...some.ran].sort()).toEqual(named("d",72));
 expect([...parts.flat()].sort()).toEqual(named("d",90).slice(72));
 expect(row.status).toBe("passed");
 expect(row.unplaced!.count).toBe(64);
 expect(nobody).toEqual(named("a",64));
},120000);

test("few declared tests: this machine tops them up with the nearest affected ones to twenty-four",async()=>{
 const {row,parts,nobody}=await landing({declared:2,affected:70});
 expect([...parts.flat()].sort()).toEqual([...named("d",2),...named("a",22)].sort());
 expect([row.unplaced!.count,row.omitted!.count]).toEqual([42,6]);
 expect(nobody).toEqual(named("a",64).slice(22));
},60000);

test("a batch of two stages selects sixty-four affected tests for each; workers run them all, this machine its share",async()=>{
 const every=fleet(()=>true),taken=await landing({declared:0,affected:200,ports:{stages:2,remote:every.remote}});
 expect(every.ran).toHaveLength(128);
 expect([taken.row.omitted!.count,taken.row.unplaced]).toEqual([72,undefined]);
 expect(taken.watched).toHaveLength(128);
 const alone=await landing({declared:0,affected:200,ports:{stages:2}});
 expect(alone.parts.flat()).toHaveLength(24);
 expect([alone.row.omitted!.count,alone.row.unplaced!.count]).toEqual([72,104]);
},120000);

test("a part that did not run leaves the gate unverified, never passed, and the other parts still run",async()=>{
 const {row,parts}=await landing({declared:49,affected:0,tests:(files,part)=>part===2?{passed:false,lines:[],failures:[],expired:files.map(file=>({file,holder:"busy"}))}:{passed:true,lines:[]}});
 expect(parts.map(part=>part.length)).toEqual([24,24,1]);
 expect([row.status,row.verdict]).toEqual(["unverified","unverified"]);
},60000);

test("a certain red in one part starts no further part and is reported with what did not run",async()=>{
 const {row,parts}=await landing({declared:49,affected:0,tests:files=>({passed:false,lines:["red"],failures:[{file:files[0]!,names:["x"],detail:"x"}]})});
 expect(parts).toHaveLength(1);
 expect([row.status,row.verdict,row.blame?.length]).toEqual(["failed","caused",1]);
 expect(row.detail.join("\n")).toContain("25 more test file(s) not run: an earlier part is red");
},60000);

test("a certain failure of another gate starts no further part",async()=>{
 const running=Promise.withResolvers<void>(),failed=Promise.withResolvers<void>();
 const {row,parts}=await landing({declared:49,affected:0,ports:{typecheck:async()=>{await running.promise;setTimeout(failed.resolve,50);return {passed:false,lines:["lib/a.ts: TS2322"],blame:["lib/a.ts"]};}},tests:async()=>{running.resolve();await failed.promise;await Bun.sleep(100);return {passed:true,lines:[]};}});
 expect(parts).toHaveLength(1);
 expect(row.status).toBe("skipped");
},60000);

test("the fleet circuit counts each part: two refusals end the request for the third",async()=>{
 let asked=0,cancelled=false;
 const {row,parts}=await landing({declared:0,affected:49,ports:{remote:async({gate,signal})=>{
  if(gate.kind!=="tests")return {kind:"unavailable",reason:"no-idle-worker",detail:"busy"};
  if(++asked<3)return {kind:"unavailable",reason:"infrastructure",detail:"down"};
  return new Promise(accept=>signal!.addEventListener("abort",()=>{cancelled=true;accept({kind:"unavailable",reason:"cancelled",detail:""});},{once:true}));
 }}});
 expect([asked,cancelled]).toEqual([3,true]);
 expect(parts.flat()).toHaveLength(24);
 expect([row.status,row.unplaced!.count]).toEqual(["passed",25]);
},60000);

test("a selection that cannot be made leaves the gate unverified with its reason, and the declared tests still run",async()=>{
 const {row,parts,notices}=await landing({declared:2,affected:"refused"});
 expect(parts.flat().sort()).toEqual(named("d",2).sort());
 expect([row.status,row.verdict]).toEqual(["unverified","unverified"]);
 expect(row.detail[0]).toContain("a suite table is unreadable");
 expect(notices.join("\n")).not.toContain("more");
},60000);

test("the ranked selection names the direct importers first and never refuses for its size; without ranking it still refuses",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-ranked-")),write=(path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
 try{
  write("area/m.ts","export const m=1;\n");write("area/via.ts",'export {m} from "./m.ts";\n');
  write("area/far/🧪️tests/🟦️.ts",'import {test} from "bun:test";\nimport "../../via.ts";\n');
  write("area/z/🧪️tests/🟦️.ts",'import {test} from "bun:test";\nimport "../../m.ts";\n');
  write("area/b/🧪️tests/🟦️.ts",'import {test} from "bun:test";\nimport "../../m.ts";\n');
  const real=readTestFilePolicyV1(),policy={...real,affected:{...real.affected,scanRoots:["area"],wideImporters:100,maximumTests:2}};
  const order=["area/b/🧪️tests/🟦️.ts","area/z/🧪️tests/🟦️.ts","area/far/🧪️tests/🟦️.ts"];
  expect((await selectAffectedTestsV1(root,["area/m.ts"],new Map(),policy,{cacheDirectory:join(root,"cache"),ranked:true})).tests).toEqual(order);
  await expect(selectAffectedTestsV1(root,["area/m.ts"],new Map(),policy,{cacheDirectory:join(root,"cache")})).rejects.toBeDefined();
 }finally{rmSync(root,{recursive:true,force:true});}
});
