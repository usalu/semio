import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { resolve } from "node:path";
import { componentSnapshotLockScopeV1 } from "../📸️plan/🧭️closure/🟦️.ts";
import Ajv from "ajv";
import { componentInvocationArgumentsV1, componentPassInvocationArgumentsV1, runComponentDescribeV1 } from "../📋️contract/🟦️.ts";
import supportCases from "./🔣️describe-support.json" with {type:"json"};
import supportSchema from "./📐️describe-support.json" with {type:"json"};
import {Database} from "bun:sqlite";
import argsCases from "./🔣️component-args.json" with {type:"json"};
import argsSchema from "./📐️component-args.json" with {type:"json"};
import passCases from "./🔣️pass-args.json" with {type:"json"};
import passSchema from "./📐️pass-args.json" with {type:"json"};
import lockAdmission from "./🔣️lock-admission.json" with {type:"json"};
import schedulerSources from "./🔣️scheduler-source.json" with {type:"json"};

const driver = readFileSync(new URL("../🟦️.ts", import.meta.url), "utf8");
const capture = readFileSync(new URL("../📸️capture/🟦️.ts", import.meta.url), "utf8");
const script = readFileSync(new URL("../📜️script.ts", import.meta.url), "utf8");
const body = (name: string): string => {
  const source = name === "prepareComponentCutCandidatesV1" ? capture : driver;
  const start = source.indexOf(`export async function ${name}`);
  expect(start).toBeGreaterThan(0);
  const next = source.indexOf("\n/** ", start);
  return source.slice(start, next < 0 ? undefined : next);
};

test("release receipts bind the digest to the plan job and lockfile checkout",()=>{
 expect(driver).toContain("nativeBuildPipelinePlanV1(repoRoot, pipeline, mode, work.components)");
 expect(driver).toContain('lockfile=resolve(repoRoot,"Cargo.lock")');
 expect(driver).toContain("sourceDigest:releaseJobSourceDigestV1(repoRoot)");
});

test("the held component cut checks the broker before emitter work",()=>{
  const held=driver.indexOf("await requireCheckoutSnapshotRootV1(root, repoRoot)"),run=driver.indexOf("return await run(root,proof.digest)",held);
  const rooted=driver.indexOf("async function runRepositoryComponentDriverRootedV1"),check=driver.indexOf("requireNativeBuildSchedulerCompatibilityV1(",rooted),emitter=driver.indexOf("await ensurePinnedDescriptorEmitterV1(",rooted);
  expect(held).toBeGreaterThan(0);expect(run).toBeGreaterThan(held);expect(check).toBeGreaterThan(rooted);expect(emitter).toBeGreaterThan(check);
});

test("held guest uses its admitted host tool generation",()=>{
 const match=/const schedulerSource=(\{[^\n]+\});/u.exec(driver);expect(match).not.toBeNull();
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(`return (${match![1]});`),select=new Function("repoRoot","sourceRoot","heldSource","toolRoot","resolve",code),db=new Database(":memory:");
 try{for(const row of schedulerSources){const actual=select(row.origin,row.source,row.held,row.code,resolve),oracle=db.query("SELECT ?1 <> ?2 AND NOT (?3 AND ?4 = ?1) AS snapshot").get(row.origin,row.source,Number(row.held),row.code) as {snapshot:number};expect(actual.cwd,row.name).toBe(row.source);expect(actual.originCwd,row.name).toBe(row.origin);expect(actual.schedulerFromPreparedCut===true,row.name).toBe(Boolean(oracle.snapshot));expect(Boolean(oracle.snapshot),row.name).toBe(row.snapshot);}}finally{db.close();}
});

test("the component route can request a fresh Cargo lane without replacing the emitter selection", () => {
  expect(new Ajv({strict:true,allowUnionTypes:true}).compile(argsSchema)(argsCases)).toBe(true);
  for (const row of argsCases) {
    let independent: unknown = null;
    try {
      const {values, tokens} = parseArgs({args:row.args, tokens:true, options:{manifest:{type:"string"}, "published-emitter":{type:"string"}, "fresh-lane":{type:"boolean"},facet:{type:"string"}}});
      if (values.manifest && (values.facet===undefined || values.facet==="model" || values.facet==="browser") && new Set(tokens.map(token=>token.kind==="option"?token.name:token.kind)).size===tokens.length) {
        independent = {manifest:values.manifest, ...(values["published-emitter"]===undefined?{}:{publishedEmitter:values["published-emitter"]}), freshLane:values["fresh-lane"]===true,facet:values.facet??"browser"};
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
  expect(describe).toContain("...(snapshotSources===undefined?{}:{snapshotSources})");
});

test("component owner preparation reuses the Cargo owner preparation and names no generator", () => {
  const helper = capture.split("async function prepareComponentOwnersV1")[1]!.split("\n}\n")[0]!;
  expect(helper).toContain("prepareCargoWorkspaceInvocation(");
  expect(helper).toContain("componentOwnerPreparationArgumentsV1(pass)");
  expect(driver).not.toContain("prepareCargoOwners?");
  expect(driver).not.toMatch(/graph-generate|composition-prepare|📜️script\.ts"?,\s*\["composition/u);
});

test("a requested prototype snapshot uses the same proved source root as a release build", () => {
  const entry = body("buildComponentClosureV1");
  expect(entry).toContain("snapshotSources:planned.snapshotSources");expect(entry).toContain("snapshotSources:options.snapshotSources");
  const rooted = driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]!;
  expect(rooted).toContain('mode !== "release" && !options.snapshotSources && declared === repoRoot');
  expect(rooted).toContain('typeof options.snapshotSources === "string"');
  expect(rooted).toContain('declared !== repoRoot && requested !== undefined && requested !== declared');
  expect(rooted).toContain('const root = requested ??');
  expect(rooted).toContain('checkoutSnapshotOfV1(requested, repoRoot)');
  expect(rooted).toContain('snapshot = lstatSync(requested)');
  expect(rooted).toContain('if (!snapshot.isDirectory())');
  const capture = rooted.indexOf("captureRepositoryComponentSnapshotV1(");
  const proof = rooted.indexOf("requireCheckoutSnapshotRootV1(root, repoRoot)");
  const run = rooted.indexOf("return await run(root,proof.digest)");
  expect(capture).toBeGreaterThan(0);
  const hold = rooted.indexOf("holdCheckoutSnapshotV1(repoRoot, basename(root))");
  expect(hold).toBeGreaterThan(capture);
  expect(proof).toBeGreaterThan(hold);
  expect(run).toBeGreaterThan(proof);
});

test("pre-capture component preparation uses the issued original and the normal owner recipe",()=>{const entry=body("prepareComponentCutCandidatesV1");expect(entry).toContain("requireIssuedResourceControlInvocationV1(control,invocation)");expect(entry).toContain("sameCallerCheckoutV1(authority.original,repoRoot)");expect(entry).toContain("componentPassPlanV1(repoRoot,pluginIds,mode)");expect(entry).toContain("await prepareComponentOwnersV1(repoRoot,plan,invocation,environment,control,componentDescriptorCargoOwnersV1(repoRoot,mode,true))");});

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
 expect(entry).toContain("componentsDescribePlanV1(");expect(readFileSync(new URL("../📸️plan/🧭️closure/🟦️.ts",import.meta.url),"utf8")).toContain("snapshotSources:snapshotSources===true?true as const:snapshotRoot");
 expect(entry).toContain("snapshotSettle:componentSnapshotLockSettlementV1(");
 expect(body("buildComponentClosureV1")).toContain("componentSnapshotLockSettlementV1(repoRoot,pluginIds,mode,livePlan,owners.map(row=>relative(repoRoot,row.manifest).split(sep).join(\"/\")))");
 const rooted=driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]!;
 for(const proof of ["requested !== declared","checkoutSnapshotOfV1(requested, repoRoot)","holdCheckoutSnapshotV1(repoRoot, basename(root))","requireCheckoutSnapshotRootV1(root, repoRoot)"])expect(rooted).toContain(proof);
});

test("selected and uncertain lock plans retain the admitted Cargo resolver",async()=>{
 const signature="function componentSnapshotLockSettlementV1",start=capture.indexOf(signature),end=capture.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(capture.slice(start,end));
 const db=new Database(":memory:");
 const pass={passes:[{manifest:"/live/plugin/Cargo.toml"}]},ensure=async()=>({}),signal=new AbortController().signal;
 try{for(const row of lockAdmission){
  const calls:string[]=[];
  const run=new Function("componentSnapshotPlanV1","settleSnapshotCargoLocksV1","relative","sep","DESCRIPTOR_EMITTER_MANIFEST_V1","cargoWorkspaceForManifest","componentSnapshotLockScopeV1",code+";return componentSnapshotLockSettlementV1")(
   ()=>{if(row.plan==="unresolved")throw Error("uncertain plan");return row.plan==="jobs"?{...pass,jobs:[{}]}:pass;},
   async(input:{ensure?:unknown;scope?:unknown})=>{
    expect(input.ensure).toBe(ensure);
    calls.push(input.scope?"selected":"all");
    if(row.fails)throw Error("lock resolution failed");
    return [];
   },
   (_root:string,manifest:string)=>manifest.slice(6),"/","Cargo.toml",()=>({manifest:"Cargo.toml"}),componentSnapshotLockScopeV1);
  const pending=run("/live",new Set(["layout"]),"prototype",pass)(ensure)({stage:"/capture",files:[],signal});
  if(row.fails)await expect(pending).rejects.toThrow("lock resolution failed");
  else expect(await pending).toEqual([]);
  const oracle=db.query("SELECT CASE WHEN ?='selected' THEN 'selected' ELSE 'all' END AS scope").get(row.plan) as {scope:string};
  expect(calls).toEqual([oracle.scope]);expect(calls).toEqual([row.scope]);expect(calls.length).toBe(row.calls);
 }}finally{db.close();}
});

test("the component capture owns the Cargo registry before running staged Cargo",async()=>{
 const signature="async function captureRepositoryComponentSnapshotV1",start=capture.indexOf(signature),end=capture.indexOf("\n/** ",start);
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(capture.slice(start,end));
 const names=["holdOwnedRunSourceV1","scriptInvocationEnvironment","withRepositoryCompilerStoreV1","readNativeStorageReservationPolicyV1","requireNativeStoragePathV1","acquireQueuedResourceLease","randomBytes","captureCheckoutSnapshotV1","withCompilerWorkspaceSharedWriteV1","stagedCargoLockEnsurerV1","captureOwnedCommandResultV1","settleSnapshotCargoLocksV1"];
 const root="/live",stage="/stage",home="/rust/Cargo",signal=new AbortController().signal,control={signal},writer={signal};
 for(const {fails} of lockAdmission.filter(row=>row.scope==="selected")){
  const calls:string[]=[];
  const run=new Function(...names,code+";return captureRepositoryComponentSnapshotV1")(
   async()=>undefined,
   (_inv:unknown,env:unknown)=>env,
   async(workspace:string,_mode:unknown,original:unknown,_env:unknown,body:Function)=>{expect(workspace).toBe(root);expect(original).toBe(control);calls.push("store");return body({environment:{CARGO_HOME:home},storage:{backing:{root:"/rust"}},control},control);},
   ()=>({leaseDirectory:"/leases"}),
   (storage:string,path:string)=>{expect(storage).toBe("/rust");expect(path).toBe(home);},
   async(lease:{resource:string;mode:string;control:unknown;signal:AbortSignal})=>{expect(lease).toMatchObject({resource:"cargo:registry:"+home,mode:"shared",control,signal});calls.push("registry");return {release:()=>calls.push("release")};},
   ()=>({toString:()=>"owner"}),
   async(request:{workspace:string;signal:AbortSignal;settle:Function})=>{expect(request.workspace).toBe(root);expect(request.signal).toBe(signal);calls.push("capture");await request.settle({stage,signal});return {root:stage};},
   async(_storage:unknown,_leases:unknown,original:unknown,body:Function,operation:string)=>{expect(original).toBe(control);expect(operation).toBe("offline-workspace-lock");calls.push("writer");return body(writer);},
   (cargo:Function)=>()=>cargo(["update","--offline"],stage,signal),
   async(program:string,args:string[],cwd:string,options:{env:unknown;control:unknown})=>{expect(program).toBe("cargo");expect(args).toEqual(["update","--offline"]);expect(cwd).toBe(stage);expect(options.control).toBe(writer);expect(options.env).toEqual({CARGO_HOME:home,CARGO_NET_OFFLINE:"true"});calls.push("cargo");if(fails)throw Error("staged Cargo failed");return {signal:null,status:0,stdout:"",stderr:""};},
   async(input:{stage:string;ensure:Function})=>{expect(input.stage).toBe(stage);await input.ensure();return [];});
  const pending=run(root,"prototype",{invocation:{},control,environment:{}},{});
  if(fails)await expect(pending).rejects.toThrow("staged Cargo failed");
  else expect(await pending).toBe(stage);
  expect(calls).toEqual(["store","registry","capture","writer","cargo","release"]);
 }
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
 const entry=body("describeComponentsV1");expect(entry).toContain("new SupportScript(");expect(entry).toContain("repoRoot,invocation).run([],onPublished)");
});

test("describe forwards the verified prototype emitter into the normal descriptor writer", () => {
  const entry=body("describeComponentsV1");
  expect(entry).toContain("platform:process.platform");expect(readFileSync(new URL("../📸️plan/🧭️closure/🟦️.ts",import.meta.url),"utf8")).toContain("descriptorEmitterPinArgumentsV1(publishedEmitter,input.mode,input.platform)");
  expect(entry).toContain('describeMode:"write"');
  expect(entry).toContain("...(emitterPin===undefined?{}:{emitterPin})");
  const rooted=driver.slice(driver.indexOf("async function runRepositoryComponentDriverRootedV1"));
  expect(rooted.indexOf("await ensurePinnedDescriptorEmitterV1(")).toBeGreaterThan(rooted.indexOf('if(mode!=="prototype"'));
});

test("managed source selects manifest and plan before the runtime driver",()=>{const entry=body("buildComponentClosureV1");expect(script).toContain("authority.sourceRoot");expect(entry).toContain("componentSnapshotPlanV1(repoRoot,sourceRoot,pluginIds,mode)");expect(driver).toContain("snapshotTargets?componentStageTargetV1(sourceRoot,toSource(row.manifest),replaced.find(plugin=>plugin.alternatePackage===row.name))");expect(driver).toContain("workspace:repoRoot,invocation:options.invocation");});


test("the actual prototype runtime gate uses the declared or requested source",async()=>{
 const rows=JSON.parse(readFileSync(new URL("./🔣️source-gate.json",import.meta.url),"utf8"));
 expect(new Ajv({strict:true,allowUnionTypes:true}).compile({type:"array",items:{type:"object",additionalProperties:false,required:["name","declared","requested","expected","proof","settles"],properties:{name:{type:"string"},declared:{type:"string"},requested:{type:["string","boolean","null"]},expected:{type:"string"},proof:{type:"boolean"},settles:{type:"boolean"}}}})(rows)).toBe(true);
 const source="async function runRepositoryComponentDriverV1"+driver.split("async function runRepositoryComponentDriverV1")[1]!.split("\n}\n")[0]+"\n}";
 const code=new Bun.Transpiler({loader:"ts"}).transformSync(source), names=["createCompilerRoomBuildV1","readNativeCallerAuthorityV1","runRepositoryComponentDriverRootedV1","checkoutSnapshotOfV1","lstatSync","captureRepositoryComponentSnapshotV1","holdCheckoutSnapshotV1","basename","requireCheckoutSnapshotRootV1","isConcurrentEditV1","forgetCheckoutSnapshotStepV1","snapshotStepOwnerV1","withPreparedPlaygroundProductsV1"];
 for(const row of rows){const seen:string[]=[],settle=()=>async()=>{seen.push("settle");return [];},run=new Function(...names,code+";return runRepositoryComponentDriverV1")(()=>({}),()=>({sourceRoot:row.declared}),async(_workspace:string,root:string)=>{seen.push("run:"+root);return root;},()=>true,()=>({isDirectory:()=>true}),async(_workspace:string,_mode:unknown,_options:unknown,_request:unknown,reconcile?:typeof settle)=>{await reconcile?.()();return "/snapshot";},async()=>{seen.push("hold");},(path:string)=>path,async()=>{seen.push("proof");return {digest:"digest"};},()=>false,async()=>{},()=>({step:undefined,owner:undefined}),async(_root:unknown,_invocation:unknown,_control:unknown,build:()=>Promise<unknown>)=>build());
  expect(await run("/live","prototype",{}, {invocation:{capabilities:{}},environment:{},control:{},log:()=>{},snapshotSettle:settle,...(row.requested===null?{}:{snapshotSources:row.requested})})).toBe(row.expected);
  expect(seen.includes("proof")).toBe(row.proof);expect(seen.includes("settle")).toBe(row.settles);expect(seen.at(-1)).toBe("run:"+row.expected);
 }
});

test("the pass route takes one workspace and every plugin id of the pass once, and the driver builds it as one closure", () => {
  expect(new Ajv({strict:true,allowUnionTypes:true}).compile(passSchema)(passCases)).toBe(true);
  for (const row of passCases) {
    let independent: unknown = null;
    try {
      const {values, tokens} = parseArgs({args:row.args, tokens:true, options:{workspace:{type:"string"}, component:{type:"string", multiple:true}}});
      const ids = values.component ?? [];
      if (values.workspace && ids.length && ids.every(id => /^[A-Za-z0-9][A-Za-z0-9_-]{0,127}$/u.test(id)) && new Set(ids).size === ids.length && tokens.filter(token => token.kind === "option" && token.name === "workspace").length === 1 && tokens.every(token => token.kind === "option")) independent = {workspace:values.workspace, components:ids};
    } catch {}
    expect(independent).toEqual(row.expected);
    if (row.expected === null) expect(() => componentPassInvocationArgumentsV1(row.args)).toThrow();
    else expect(componentPassInvocationArgumentsV1(row.args)).toEqual(row.expected);
  }
  expect(script).toContain('register("pass",ComponentPassScript)');
  expect(body("buildComponentPassV1")).toContain("buildComponentClosureV1(repoRoot,new Set(pass.components)");
});
