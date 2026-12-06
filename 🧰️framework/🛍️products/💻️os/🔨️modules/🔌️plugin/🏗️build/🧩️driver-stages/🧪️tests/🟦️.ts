import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import Ajv from "ajv";
import { componentInvocationArgumentsV1, runComponentDescribeV1 } from "../📋️contract/🟦️.ts";
import supportCases from "./🔣️describe-support.json" with {type:"json"};
import supportSchema from "./📐️describe-support.json" with {type:"json"};
import {Database} from "bun:sqlite";
import argsCases from "./🔣️component-args.json" with {type:"json"};
import argsSchema from "./📐️component-args.json" with {type:"json"};

const driver = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const script = readFileSync(new URL("../📜️script.ts", import.meta.url), "utf8");
const body = (name: string): string => {
  const start = driver.indexOf(`export async function ${name}`);
  expect(start).toBeGreaterThan(0);
  const next = driver.indexOf("\n/** ", start);
  return driver.slice(start, next < 0 ? undefined : next);
};

test("the held component cut checks the broker before emitter work",()=>{
  const held=driver.indexOf("await requireCheckoutSnapshotRootV1(root, repoRoot)"),run=driver.indexOf("runRepositoryComponentDriverRootedV1(repoRoot,root",held);
  const rooted=driver.indexOf("async function runRepositoryComponentDriverRootedV1"),check=driver.indexOf("requireNativeBuildSchedulerCompatibilityV1(",rooted),emitter=driver.indexOf("await ensurePinnedDescriptorEmitterV1(",rooted);
  expect(held).toBeGreaterThan(0);expect(run).toBeGreaterThan(held);expect(check).toBeGreaterThan(rooted);expect(emitter).toBeGreaterThan(check);
});

test("the component route can request a fresh Cargo lane without replacing the emitter selection", () => {
  expect(new Ajv({strict:true,allowUnionTypes:true}).compile(argsSchema)(argsCases)).toBe(true);
  for (const row of argsCases) {
    let independent: unknown = null;
    try {
      const {values, tokens} = parseArgs({args:row.args, tokens:true, options:{manifest:{type:"string"}, "published-emitter":{type:"string"}, "fresh-lane":{type:"boolean"}}});
      if (values.manifest && new Set(tokens.map(token=>token.kind==="option"?token.name:token.kind)).size===tokens.length) {
        independent = {manifest:values.manifest, ...(values["published-emitter"]===undefined?{}:{publishedEmitter:values["published-emitter"]}), freshLane:values["fresh-lane"]===true};
      }
    } catch {}
    expect(independent).toEqual(row.expected);
    if (row.expected === null) expect(() => componentInvocationArgumentsV1(row.args)).toThrow();
    else expect(componentInvocationArgumentsV1(row.args)).toEqual(row.expected);
  }
  expect(script).toContain("freshLane: component.freshLane");
  expect(body("buildComponentClosureV1")).toContain("freshLane: options.freshLane");
  expect(driver).toContain("fresh:options.freshLane");
});

test("every component build entry prepares declared crate preparations before the driver admits sources", () => {
  const entry = body("buildComponentClosureV1");
  expect(entry.indexOf("await prepareComponentOwnersV1(")).toBeGreaterThan(0);
  expect(entry.indexOf("await prepareComponentOwnersV1(")).toBeLessThan(entry.indexOf("runRepositoryComponentDriverV1("));
  const describe=body("describeComponentsV1");
  expect(describe).toContain("runComponentDescribeV1(");
  expect(describe).toContain("prepare:()=>prepareComponentOwnersV1(");
  expect(describe).toContain("build:()=>runRepositoryComponentDriverV1(");
  expect(describe).toContain("snapshotSources ? {snapshotSources:true as const}");
});

test("component owner preparation reuses the Cargo owner preparation and names no generator", () => {
  const helper = driver.split("async function prepareComponentOwnersV1")[1]!.split("\n}\n")[0]!;
  expect(helper).toContain("prepareCargoWorkspaceInvocation(");
  expect(helper).toContain("componentOwnerPreparationArgumentsV1(pass)");
  expect(driver).not.toContain("prepareCargoOwners?");
  expect(driver).not.toMatch(/graph-generate|composition-prepare|📜️script\.ts"?,\s*\["composition/u);
});

test("a requested prototype snapshot uses the same proved source root as a release build", () => {
  const entry = body("buildComponentClosureV1");
  expect(entry).toContain("snapshotSources: options.snapshotSources");
  const rooted = driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]!;
  expect(rooted).toContain('mode !== "release" && !options.snapshotSources');
  expect(rooted).toContain('typeof options.snapshotSources === "string"');
  expect(rooted).toContain('declared !== repoRoot && requested !== undefined && requested !== declared');
  expect(rooted).toContain('const root = requested ??');
  expect(rooted).toContain('checkoutSnapshotOfV1(requested, repoRoot)');
  expect(rooted).toContain('lstatSync(requested).isDirectory()');
  const capture = rooted.indexOf("captureCheckoutSnapshotV1(");
  const proof = rooted.indexOf("requireCheckoutSnapshotRootV1(root, repoRoot)");
  const run = rooted.indexOf("runRepositoryComponentDriverRootedV1(repoRoot,root");
  expect(capture).toBeGreaterThan(0);
  const hold = rooted.indexOf("holdCheckoutSnapshotV1(repoRoot, basename(root))");
  expect(hold).toBeGreaterThan(capture);
  expect(proof).toBeGreaterThan(hold);
  expect(run).toBeGreaterThan(proof);
});

test("pre-capture component preparation uses the issued original and the normal owner recipe",()=>{const entry=body("prepareComponentCutCandidatesV1");expect(entry).toContain("requireIssuedResourceControlInvocationV1(control,invocation)");expect(entry).toContain("sameCallerCheckoutV1(authority.original,repoRoot)");expect(entry).toContain("componentPassPlanV1(repoRoot,pluginIds,mode)");expect(entry).toContain("await prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control)");});

test("prepared component builds plan from the held cut and lend proof to both publication stages",()=>{const entry=body("buildComponentClosureV1"),authority=readFileSync(new URL("../📸️plan/🧭️authority/🟦️.ts",import.meta.url),"utf8");expect(entry).toContain("requireComponentSourcePlanV1");expect(authority).toContain("requirePreparedComponentCutPlanV1(value.preparedCut,invocation,control,pluginIds)");expect(entry).toContain("preparedCut:options.preparedCut");expect(driver).toContain("preparedCut:options.preparedCut");expect(driver).toContain("sourceRoot,options.preparedCut");});

test("component plans fund their compiler store by declared work", async () => {
  const {nativeReleaseWorkUnitsV1} = await import("../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/📋️contract/🟦️.ts");
  const {progressDeadlinePolicyV1} = await import("../../../../../../../🔨️modules/🏃️process/⏱️budget/🟦️.ts");
  const {Database} = await import("bun:sqlite"), rows = JSON.parse(readFileSync(new URL("./🔣️release-budget.json", import.meta.url), "utf8"));
  const validate = new Ajv({strict:true}).compile({type:"array",items:{type:"object",additionalProperties:false,required:["packages","jobs","maximumMilliseconds"],properties:{packages:{type:"array",items:{type:"integer",minimum:0}},jobs:{type:"integer",minimum:0},maximumMilliseconds:{type:"integer",minimum:1}}}});
  expect(validate(rows)).toBe(true);
  const db = new Database(":memory:");
  try { for (const row of rows) {
    const plan = {passes:row.packages.map((count:number)=>({packages:Array.from({length:count},()=>({}))})),jobs:Array.from({length:row.jobs},()=>({}))};
    const units = nativeReleaseWorkUnitsV1(plan as never), policy = progressDeadlinePolicyV1("native-release",units,{});
    const oracle = db.query("SELECT min(86400000,21600000+600000*(coalesce((SELECT sum(value) FROM json_each(?1)),0)+?2)) AS value").get(JSON.stringify(row.packages),row.jobs) as {value:number};
    expect(policy.maximumMilliseconds).toBe(row.maximumMilliseconds); expect(policy.maximumMilliseconds).toBe(oracle.value);
  }} finally {db.close();}
  expect(driver).toContain('options.releaseWorkUnits ?? nativeReleaseWorkUnitsV1(plan)');
  expect(body("buildComponentClosureV1")).toContain("runRepositoryComponentDriverV1(repoRoot,mode,plan");
});

test("describe forwards the retained snapshot to the proved write-mode driver",()=>{
 const entry=body("describeComponentsV1");
 expect(entry).toContain('describeMode:"write"');
 expect(entry).toContain("{snapshotSources:snapshotRoot}");
 const rooted=driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]!;
 for(const proof of ["requested !== declared","checkoutSnapshotOfV1(requested, repoRoot)","holdCheckoutSnapshotV1(repoRoot, basename(root))","requireCheckoutSnapshotRootV1(root, repoRoot)"])expect(rooted).toContain(proof);
});

test("describe publishes support before preparation only for browser",async()=>{
 expect(new Ajv({strict:true}).compile(supportSchema)(supportCases)).toBe(true);
 const db=new Database(":memory:");
 try{for(const row of supportCases){
  const calls:string[]=[];const result=await runComponentDescribeV1({version:row.version,facet:row.facet},{support:async()=>{calls.push("support");},prepare:async()=>{calls.push("prepare");},build:async()=>{calls.push("build");return 42;}});
  const oracle=db.query("SELECT CASE WHEN ?1='browser' THEN json_array('support','prepare','build') ELSE json_array('prepare','build') END AS steps").get(row.facet) as {steps:string};
  expect(calls).toEqual(row.expected);expect(calls).toEqual(JSON.parse(oracle.steps));expect(result).toBe(42);
 }}finally{db.close();}
 const calls:string[]=[];await expect(runComponentDescribeV1({version:1,facet:"browser"},{support:async()=>{throw Error("support failed");},prepare:async()=>{calls.push("prepare");},build:async()=>{calls.push("build");}})).rejects.toThrow("support failed");expect(calls).toEqual([]);
 const entry=body("describeComponentsV1");expect(entry).toContain("new SupportScript(");expect(entry).toContain("repoRoot,invocation).run([])");
});
