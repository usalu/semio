/** 🧭️ Contract: a slice scope that was never measured books what narrow reads of its own kind needed, never the history of whole-workspace or other reads (a task slice of a Norm project booked 6035 MB = 1.25 x 1.15 x the newest peak of the ready read); the law equals an independent Python implementation on the live g1-m08 history of 2026-12-05.
 * @see ./🐍️.py */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {HOST_POLICY_V1} from "../../../../🏡️resident/🟨️.mjs";
import {hostSliceLineageV1,learnedHostSlicePeakV1,recordHostSlicePeakV1} from "../../🟦️.ts";
import {prepareTestFileCapacityV1} from "../../../../🔬️test-file/🛂️capacity/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

const base=mkdtempSync(join(tmpdir(),"semio-kind-fallback-"));
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const record=async(directory:string,rows:typeof fixture.history)=>{
 const environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:directory} as Record<string,string>;let clock=1_000_000;
 for(const row of rows)for(const peak of row.peaks)await recordHostSlicePeakV1(environment,peak,fixture.ceilingMegabytes,()=>clock++,row.scope,row.kind??undefined);
 return{environment,clock:()=>clock};
};

test("the learned slice peak of a scope equals the independent oracle: own runs first, then the narrow kind, never another kind",async()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify(fixture),encoding:"utf8"});expect(run.status,run.stderr).toBe(0);
 const expected=JSON.parse(run.stdout) as number[],{environment,clock}=await record(join(base,"live"),fixture.history);
 fixture.queries.forEach((query,index)=>expect(learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,query.scope,query.kind),query.name).toBe(expected[index]!));
 expect(expected[4],"an unmeasured narrow kind is unmeasured").toBe(0);expect(expected[1]!,"the owners class stays far below the task class").toBeLessThan(expected[0]!/2);
});

test("a fresh task scope no longer books the whole-workspace history: 6035 MB before, the task class with the single booking margin now, the authored prior without one",async()=>{
 const {environment,clock}=await record(join(base,"before-after"),fixture.history);
 const fresh=fixture.queries[0]!,legacy=learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,fresh.scope),narrow=learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,fresh.scope,fresh.kind);
 const margin=HOST_POLICY_V1.sliceHostElasticity.measuredBookingBasisPoints;
 expect(Math.ceil(legacy*margin/10000),"a scope read without a kind inherits the margin of the host-wide class").toBeGreaterThan(Math.ceil(narrow*margin/10000));
 const empty=await record(join(base,"owners-only"),fixture.history.filter(row=>row.kind==="owners"));
 expect(learnedHostSlicePeakV1(empty.environment,fixture.ceilingMegabytes,empty.clock,fresh.scope,fresh.kind),"no task run was ever recorded").toBe(0);
 expect(HOST_POLICY_V1.sliceHostElasticity.unmeasuredMegabytes,"the prior is below the 6035 MB of the before").toBeLessThan(6035);
 expect(HOST_POLICY_V1.sliceHostElasticity.unmeasuredMegabytes).toBeGreaterThanOrEqual(HOST_POLICY_V1.sliceHostElasticity.minimumMegabytes);
});

test("a narrow kind records into its own class and a whole-workspace read into none, both under the host-wide class",()=>{
 expect(hostSliceLineageV1("/w","tasks")).toHaveLength(3);expect(hostSliceLineageV1("/w","all")).toHaveLength(2);expect(hostSliceLineageV1("/w")).toHaveLength(2);
 expect(hostSliceLineageV1(undefined,"tasks")).toEqual(["slice:graph","slice:graph/kind:tasks"]);expect(hostSliceLineageV1()).toEqual(["slice:graph"]);
 expect(hostSliceLineageV1("/w","tasks")[1]).toBe(hostSliceLineageV1("/x","tasks")[1]);
});

test("a test file that nests `repo run` books the task prior beside its own size, not the whole-workspace history of the host",async()=>{
 const {environment,clock}=await record(join(base,"nested"),[...fixture.history.filter(row=>row.kind!=="tasks"),{scope:"/w",kind:null,peaks:[4300,4600,4400]}]),own={...environment,SEMIO_HOST_CAPACITY_TOTAL_MEGABYTES:"16384"},directory=join(base,"nested"),now=clock;
 const plain=prepareTestFileCapacityV1("kind-fallback-plain",own,undefined,{directory,now}),nested=prepareTestFileCapacityV1("kind-fallback-plain",own,["run","x:test"],{directory,now});
 const elasticity=HOST_POLICY_V1.sliceHostElasticity,wholeWorkspace=learnedHostSlicePeakV1(own,6553,clock);
 expect(wholeWorkspace,"the host-wide history is large").toBeGreaterThan(elasticity.unmeasuredMegabytes);
 const suite=nested!.request.minimumMegabytes!-elasticity.minimumMegabytes;
 expect(nested!.request.fixedMegabytes,"the nested plan adds the prior of the task kind").toBe(Math.max(plain!.request.fixedMegabytes,suite+Math.max(HOST_POLICY_V1.sliceUnlearnedMegabytes,elasticity.unmeasuredMegabytes)));
 expect(nested!.request.fixedMegabytes,"before: the host-wide history").toBeLessThan(suite+wholeWorkspace);
});

test("an exact read answers only the peaks recorded under the scope itself: another scope of the same kind is never lent to a warm booking",async()=>{
 const {environment,clock}=await record(join(base,"exact"),fixture.history),own=fixture.history[0]!,warm=own.scope+"\u0000warm";
 expect(learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,warm,own.kind??undefined)).toBeGreaterThan(0);
 expect(learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,warm,own.kind??undefined,true)).toBe(0);
 for(const peak of own.peaks)await recordHostSlicePeakV1(environment,peak,fixture.ceilingMegabytes,clock,warm,own.kind??undefined);
 expect(learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,warm,own.kind??undefined,true)).toBeGreaterThan(0);
 expect(learnedHostSlicePeakV1(environment,fixture.ceilingMegabytes,clock,own.scope,own.kind??undefined,true)).toBeGreaterThan(0);
});
