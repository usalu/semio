/** 🔓️ First-open speed floor conformance: the scenario document, the printed line and the outcome follow one JSON schema (checked with Ajv), the floor is declared in the schema-validated objective table and no code constant, a build at opt-level 0 fails it while a build at opt-level 3 passes, and the verdicts and the values equal an independent Python model on language-agnostic fixtures. */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {spawnSync} from "node:child_process";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import fixture from "./🧫️fixtures/🔣️.json" with {type:"json"};
import slo from "../../🎯️slo/🔣️.json" with {type:"json"};
import {benchJudgeV1,benchSeriesV1,benchSloIssuesV1,benchSelectV1,type BenchSloSetV1,type BenchSloV1} from "../../🟦️.ts";
import {openEnvironmentV1,openLineFromOutputV1,openOutcomeV1,openPolicyV1,openScenarioIssuesV1,openScenariosV1,openSchemaV1,openValuesV1} from "../🟦️.ts";
import {openArgumentsV1,runFirstOpenScenarioV1} from "../🏃️runner/🟦️.ts";
import {requirePinnedTestToolV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";

const oracle=join(import.meta.dir,"🐍️oracle/🐍️.py"),ajv=new Ajv({strict:false,allErrors:true}),schema=openSchemaV1 as unknown as {definitions:Record<string,unknown>};
const check=(name:string)=>ajv.compile({$ref:`#/definitions/${name}`,definitions:schema.definitions} as never);
const python=(op:string,cases:readonly unknown[]):any[]=>{const run=spawnSync(requirePinnedTestToolV1("python"),["-I",oracle],{input:JSON.stringify({op,cases}),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);};
const root=(at:string=import.meta.dir):string=>existsSync(join(at,"rust-toolchain.toml"))?at:root(join(at,".."));
const set=slo as unknown as BenchSloSetV1,floor=set.slos.find(row=>row.probe==="first-open-dag-editor")!,scenario=openScenariosV1.scenarios[0]!;
const judged=(objective:Pick<BenchSloV1,"goal"|"gate">,rate:number)=>benchJudgeV1({...floor,...objective},"neutral",benchSeriesV1({probe:floor.probe,tool:"neutral",lane:null,status:"measured",reason:null,samples:[{index:0,ok:true,exit:null,values:{fuelPerSecond:rate},startKind:null,loadPerCore:0.1}]})).status;

test("the scenario document matches its schema and the objective table names it",()=>{
 expect(check("Scenarios")(openScenariosV1)).toBe(true);
 expect(openScenarioIssuesV1()).toEqual([]);
 expect(openScenarioIssuesV1({version:1,scenarios:[scenario,scenario]})).toContain("duplicate scenario dag-editor-first-open");
 expect(openScenarioIssuesV1({version:1,scenarios:[{...scenario,quantum:scenario.fuelCap+1}]})).toContain("dag-editor-first-open: quantum exceeds the fuel cap");
 expect(openScenarioIssuesV1({version:1,scenarios:[{...scenario,minimumFuel:scenario.fuelCap+1}]})).toContain("dag-editor-first-open: minimum fuel exceeds the fuel cap");
 expect(set.probes.filter(row=>row.kind==="open").map(row=>row.scenario)).toEqual(openScenariosV1.scenarios.map(row=>row.id));
 expect(benchSloIssuesV1(set)).toEqual([]);
 expect(scenario.manifest.length).toBeLessThan(255);
 expect(readFileSync(join(root(),scenario.manifest),"utf8")).toContain("cdylib");
});

test("the floor is declared in the objective table: blocking, higher is better, a gate below the goal, and no number of it lives in the code",()=>{
 expect(floor.direction).toBe("higher");expect(floor.enforcement).toBe("blocking");expect(floor.metric).toBe("fuelPerSecond");expect(floor.tools).toEqual(["neutral"]);
 expect(floor.gate).not.toBeNull();expect(floor.goal!).toBeGreaterThan(floor.gate!);expect(floor.source).toBe("speed-floor");
 expect(benchSelectV1(set,["first-open-dag-editor-fuel-rate-min"],["nx"]).map(pair=>pair.probe.id)).toEqual(["first-open-dag-editor"]);
 for(const file of ["../🟦️.ts","../🏃️runner/🟦️.ts"]){
  const source=readFileSync(join(import.meta.dir,file),"utf8");
  expect(source.includes(String(floor.gate)),file).toBe(false);expect(source.includes(String(floor.goal)),file).toBe(false);
 }
});

test("a build at opt-level 0 fails the declared floor and a build at opt-level 3 passes it",()=>{
 const gate=floor.gate!;
 expect(fixture.declared.optimisedZero).toBeLessThan(gate);expect(fixture.declared.optimisedThree).toBeGreaterThanOrEqual(gate);expect(fixture.declared.optimisedThreeWithBookkeeping).toBeGreaterThanOrEqual(gate);
 expect(judged(floor,fixture.declared.optimisedZero)).toBe("fail");
 expect(judged(floor,fixture.declared.optimisedThree)).not.toBe("fail");
 expect(judged(floor,fixture.declared.optimisedThreeWithBookkeeping)).toBe("pass");
});

test("the verdicts around the floor equal the Python model",()=>{
 const rows=fixture.verdicts.map(row=>({...row}));
 for(const row of rows)expect(judged({goal:row.goal,gate:row.gate},row.rate),row.name).toBe(row.expected as never);
 expect(python("verdict",rows)).toEqual(rows.map(row=>row.expected));
});

test("the rate is the fuel over the wall seconds of the turns and equals the Python model, and a printed output is read the same way",()=>{
 const rows=fixture.values.map(row=>({...row}));
 for(const row of rows){
  const made=()=>openValuesV1({...scenario,minimumFuel:row.minimumFuel},row.line);
  if(row.expected===null)expect(made,row.name).toThrow();else expect(made(),row.name).toEqual(row.expected);
 }
 expect(python("values",rows)).toEqual(rows.map(row=>row.expected));
 const outputs=fixture.outputs.map(row=>({...row}));
 for(const row of outputs){
  const made=()=>openValuesV1({...scenario,minimumFuel:row.minimumFuel},openLineFromOutputV1(row.scenario,row.output));
  if(row.expected===null)expect(made,row.name).toThrow();else expect(made(),row.name).toEqual(row.expected);
 }
 expect(python("parse",outputs)).toEqual(outputs.map(row=>row.expected));
 const valid=check("Outcome");
 expect(valid(openOutcomeV1(scenario.id,openValuesV1(scenario,{fuel:30000000,wallMs:1000,turns:2,settled:true,fuelPerSecond:30000000})))).toBe(true);
 expect(valid({version:1,scenario:"x",values:{bogus:1}})).toBe(false);
 expect(()=>openOutcomeV1("nope",{})).toThrow(/Unbekanntes|Unknown/u);
});

test("the probe command and its environment come from the declared scenario",()=>{
 expect(openArgumentsV1()).toEqual(["cargo","--store=shared","--configuration=prototype","--","test","-p","semio-plugin-host-guest-laws","--lib",openPolicyV1.filter,"--","--ignored","--nocapture"]);
 expect(openEnvironmentV1(scenario)).toEqual({SEMIO_FIRST_OPEN_MANIFEST:scenario.manifest,SEMIO_FIRST_OPEN_DIST:scenario.dist,SEMIO_FIRST_OPEN_APP:scenario.app,SEMIO_FIRST_OPEN_FUEL_CAP:String(scenario.fuelCap),SEMIO_FIRST_OPEN_QUANTUM:String(scenario.quantum)});
});

test("a run forwards progress, answers the closed outcome, refuses a failed command and a cancellation",async()=>{
 const stages:string[]=[],run=(lines:readonly string[],exit:number|null)=>async(spec:{line(text:string):void})=>{for(const text of lines)spec.line(text);return {exit};};
 const ok=await runFirstOpenScenarioV1(scenario.id,new AbortController().signal,run(["FIRST-OPEN-PROGRESS {\"turns\":1}","FIRST-OPEN {\"fuel\":40000000,\"wallMs\":4000,\"turns\":2,\"settled\":false,\"fuelPerSecond\":1}"],0),stage=>stages.push(stage));
 expect(ok.values).toEqual({fuelPerSecond:10000000,fuelSpent:40000000,wallMs:4000});expect(stages).toEqual([`${scenario.id}:{"turns":1}`]);
 await expect(runFirstOpenScenarioV1(scenario.id,new AbortController().signal,run(["boom"],101))).rejects.toThrow(/boom/u);
 await expect(runFirstOpenScenarioV1(scenario.id,new AbortController().signal,run([],0))).rejects.toThrow(/FIRST-OPEN/u);
 await expect(runFirstOpenScenarioV1("nope",new AbortController().signal,run([],0))).rejects.toThrow(/Unbekanntes|Unknown/u);
 const stop=new AbortController();stop.abort(Error("stop"));
 await expect(runFirstOpenScenarioV1(scenario.id,stop.signal,run([],0))).rejects.toThrow("stop");
});

test("the build workflow runs the speed floor in a blocking job after smoke, through `repo bench run` for the declared objective and no implementation named",()=>{
 const workflow=readFileSync(join(root(),".github/workflows/build-system.yml"),"utf8"),at=workflow.indexOf("\n  first-open-floor:\n");
 expect(at).toBeGreaterThan(0);
 const job=workflow.slice(at+1);
 expect(job).toContain("needs: [smoke]");expect(job).not.toContain("continue-on-error");
 expect(job).toContain(`repo bench run --slo=${floor.id}`);expect(job).not.toMatch(/--tool=|cargo |nx |bazel /u);
 expect(job).toContain("actions/upload-artifact@");expect(job).not.toMatch(/uses: \S+@(?![0-9a-f]{40}\b)/u);
});
