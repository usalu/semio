import { expect, test } from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import { createScriptProcessEnvelope, createIssuedResourceControlV1, withScriptProcessEnvelope, withIssuedResourceOperationV1 } from "../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { Database } from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { testPythonV1 } from "../../../../../🧪️testing/🧰️toolchain/🟦️.ts";
import { componentBatchesV1, NATIVE_BUILD_DRIVER_POLICY_V1 } from "../../🟦️.ts";
import fixture from "../../🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import scenarios from "./🧫️fixtures/🔣️.json" with { type: "json" };
import { admitPassStorageV1, NativeBuildStorageShortfallV1, laneStorageShortfallDeviceV1, mountHeadroomV1, measureWriteMountsV1, batchAdditionsV1, COMPONENT_STORAGE_GATE_POLICY_V1 as policy, describeStorageGateV1, learnedBatchBytesV1, readStorageGrowthV1, recordStorageGrowthV1, storageChargeBytesV1, storageGateV1, storageGrowthKeyV1, type StorageGatePortsV1, type StorageRunV1 } from "../🟦️.ts";

const oracle = fileURLToPath(new URL("./🐍️oracle/🐍️.py", import.meta.url));
const python = (cases: unknown): unknown[] => { const result = spawnSync(testPythonV1() ?? "python3", ["-I", oracle], { input: JSON.stringify(cases), encoding: "utf8", maxBuffer: 1 << 26 }); expect(result.status, result.stderr).toBe(0); return JSON.parse(result.stdout); };
const GiB = 1024 ** 3, MiB = 1024 ** 2;
const scratch = (): string => mkdtempSync(join(tmpdir(), "o26-"));

test("runtime reserve identifies only the exclusively limiting compiler lane",async()=>{
 const rows=await Bun.file(new URL("./🧫️fixtures/runtime-lane.json",import.meta.url)).json() as {name:string;lane:string;home:string;hostDevice?:string;host:number;need:number;mounts:{device:string;available:number}[];stage:boolean;effects?:boolean;device:string|null}[];
 const {runtimeLaneShortfallDeviceV1}=await import("../🟦️.ts"),db=new Database(":memory:");
 try{const valid=new Ajv().compile(schema.definitions.RuntimeLaneShortfall);db.run("CREATE TABLE mount(device TEXT, available INTEGER)");for(const row of rows){db.run("DELETE FROM mount");for(const mount of row.mounts)db.run("INSERT INTO mount VALUES (?,?)",[mount.device,mount.available]);const oracle=db.query("SELECT (?1 <> ?2 OR (?7 IS NOT NULL AND ?7 <> ?1)) AND ?3 >= ?4 AND NOT ?5 AND NOT ?6 AND EXISTS(SELECT 1 FROM mount WHERE device=?1 AND available<?4) AND NOT EXISTS(SELECT 1 FROM mount WHERE device<>?1 AND available<?4) AS accepted").get(row.lane,row.home,row.host,row.need,Number(row.stage),Number(row.effects??false),row.hostDevice??null) as {accepted:number};const facts={laneDevice:row.lane,homeDevice:row.home,...(row.hostDevice===undefined?{}:{hostDevice:row.hostDevice}),hostBytes:row.host,neededBytes:row.need,mounts:row.mounts,stageActive:row.stage,effectsStarted:row.effects??false};expect(valid(facts),row.name).toBe(true);const actual=runtimeLaneShortfallDeviceV1(facts)??null;expect(actual,row.name).toBe(row.device);expect(Number(actual!==null),row.name).toBe(oracle.accepted);}}finally{db.close();}
});

test("only a settled attributed pass retries once after owned lane growth",async()=>{
 const {retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1}=await import("../🟦️.ts");
 for(const scenario of [{device:"lane",growth:true,expected:2},{device:"other",growth:true,expected:1},{device:undefined,growth:true,expected:1},{device:"lane",growth:false,expected:1}]){
  const failure=new NativeBuildReserveShortfallV1(3,4,scenario.device),events:string[]=[];let calls=0;
  const run=async()=>{events.push("begin");try{if(++calls===1)throw failure;return "same-cut";}finally{events.push("settled");}};
  let result:unknown;try{result=await retryNativeBuildLaneStorageV1(run,{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async needed=>{expect(needed).toBe(4);events.push("recover");return scenario.growth;}});}catch(error){result=error;}
  expect(calls).toBe(scenario.expected);expect(result).toBe(scenario.expected===2?"same-cut":failure);if(events.includes("recover"))expect(events.indexOf("settled")).toBeLessThan(events.indexOf("recover"));
 }
 expect((await import("../🟦️.ts")).runtimeLaneShortfallDeviceV1({laneDevice:"lane",homeDevice:"home",hostBytes:8,neededBytes:4,mounts:[{device:"lane",available:3}],stageActive:false,effectsStarted:true})).toBeUndefined();
 const cancel=new AbortController(),reason=Error("cancelled"),failure=new NativeBuildReserveShortfallV1(3,4,"lane");let calls=0,growths=0;
 await expect(retryNativeBuildLaneStorageV1(async()=>{calls++;throw failure;},{signal:cancel.signal,laneDevice:()=>"lane",recover:async()=>{growths++;cancel.abort(reason);return true;}})).rejects.toBe(reason);
 expect(calls).toBe(1);expect(growths).toBe(1);
 calls=0;growths=0;await expect(retryNativeBuildLaneStorageV1(async()=>{calls++;throw failure;},{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async()=>{growths++;return true;}})).rejects.toBe(failure);
 expect(calls).toBe(2);expect(growths).toBe(1);
});

test("provisional backing requires settled owner verification",async()=>{
 const row=await Bun.file(new URL("./🧫️fixtures/provisional-backing.json",import.meta.url)).json(),valid=new Ajv().compile(schema.definitions.ProvisionalMountedBacking),db=new Database(":memory:");
 try{expect(valid(row)).toBe(true);for(const verified of [undefined,false,true]){const {retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1}=await import("../🟦️.ts"),failure=new NativeBuildReserveShortfallV1(3,4,undefined,row),events:string[]=[];let calls=0;const result=await retryNativeBuildLaneStorageV1(async()=>{events.push("run");try{if(++calls===1)throw failure;return "ok";}finally{events.push("settled");}},{signal:new AbortController().signal,laneDevice:()=>"3",recover:async()=>{events.push("recover");return true;},...(verified===undefined?{}:{verifyProvisional:async(value:unknown)=>{expect(value).toEqual(row);events.push("verify");return verified;}})}).catch(error=>error);const oracle=db.query("SELECT CASE WHEN ? THEN 2 ELSE 1 END AS runs").get(Number(verified===true)) as {runs:number};expect(calls).toBe(oracle.runs);expect(result).toBe(verified===true?"ok":failure);if(verified!==undefined)expect(events.indexOf("settled")).toBeLessThan(events.indexOf("verify"));if(verified===true)expect(events.indexOf("verify")).toBeLessThan(events.indexOf("recover"));}}finally{db.close();}
});

test("provisional backing waits only under owner verification",async()=>{
 const row=await Bun.file(new URL("./🧫️fixtures/provisional-backing.json",import.meta.url)).json(),{retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1}=await import("../🟦️.ts"),failure=new NativeBuildReserveShortfallV1(3,4,undefined,row),reason=Error("cancelled");
 for(const mode of ["relieved","expired","cancelled"]){const controller=new AbortController(),events:string[]=[];let calls=0;const actual=await retryNativeBuildLaneStorageV1(async()=>{events.push("run");if(++calls===1)throw failure;return "ok";},{signal:controller.signal,laneDevice:()=>"3",verifyProvisional:async()=>{events.push("verify");return true;},recover:async()=>{events.push("recover");return false;},waitProvisional:async()=>{events.push("wait");if(mode==="cancelled")controller.abort(reason);return mode!=="expired";}}).catch(error=>error);expect(actual).toBe(mode==="relieved"?"ok":mode==="cancelled"?reason:failure);expect(calls).toBe(mode==="relieved"?2:1);expect(events.slice(0,4)).toEqual(["run","verify","recover","wait"]);}
});

test("provisional backing changed during recovery never replays",async()=>{
 const row=await Bun.file(new URL("./🧫️fixtures/provisional-backing.json",import.meta.url)).json(),{retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1}=await import("../🟦️.ts"),failure=new NativeBuildReserveShortfallV1(3,4,undefined,row);let calls=0,checks=0;
 const actual=await retryNativeBuildLaneStorageV1(async()=>{calls++;throw failure;},{signal:new AbortController().signal,laneDevice:()=>"3",verifyProvisional:async()=>++checks===1,recover:async()=>true}).catch(error=>error);expect(actual).toBe(failure);expect(calls).toBe(1);expect(checks).toBe(2);
});

test("actual provisional owner checks original storage before physical facts",async()=>{
 const row=await Bun.file(new URL("./🧫️fixtures/provisional-backing.json",import.meta.url)).json(),path=new URL("../../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url),source=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);let declaration:ts.VariableDeclaration|undefined;const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(source)==="verifyProvisional")declaration=node;ts.forEachChild(node,visit);};visit(source);if(!declaration?.initializer)throw Error("Actual provisional owner required");const code=ts.transpileModule("return "+declaration.initializer.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const mode of ["valid","changed","host-short","owner-failure"]){const events:string[]=[],marker=Error("original owner failure"),control={},store={control,storage:{backing:{root:row.root,identity:row.backingIdentity},recheck:async()=>{events.push("recheck");if(mode==="owner-failure")throw marker;}}},ports={control,store,lane:{build:row.mounts[0].path},checkResourceLeaseControl:()=>{},readNativeStorageReservationPolicyV1:()=>({root:row.root}),observeProvisionalMountedBackingV1:()=>{events.push("observe");return mode==="changed"?{...row,backingInode:"other"}:row;},nativeImageBackingFilenameV1:()=>"fixed.dmg",nativeStatfsSyncV1:()=>({bavail:mode==="host-short"?3:8,bsize:1}),requireNativeStoragePathV1:()=>{}};const verify=Function(...Object.keys(ports),code)(...Object.values(ports)) as (value:unknown)=>Promise<boolean>;const actual=await verify(row).catch(error=>error);expect(actual,mode).toBe(mode==="owner-failure"?marker:mode==="valid");expect(events[0],mode).toBe("recheck");if(mode!=="owner-failure")expect(events[1],mode).toBe("observe");}
});

test("actual provisional wait is bounded and rechecks before every recovery",async()=>{
 const row=await Bun.file(new URL("./🧫️fixtures/provisional-backing.json",import.meta.url)).json(),path=new URL("../../../../../../../🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts",import.meta.url),source=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true);let declaration:ts.VariableDeclaration|undefined;const visit=(node:ts.Node)=>{if(ts.isVariableDeclaration(node)&&node.name.getText(source)==="waitProvisional")declaration=node;ts.forEachChild(node,visit);};visit(source);if(!declaration?.initializer)throw Error("Actual provisional wait required");const code=ts.transpileModule("return "+declaration.initializer.getText(source),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 for(const mode of ["relieved","changed","expired"]){let now=0,checks=0,recoveries=0;const events:string[]=[],ports={Date:{now:()=>now},COMPONENT_STORAGE_GATE_POLICY_V1:{provisionalWaitMilliseconds:10,pollMilliseconds:5},say:()=>{},language:"en",control:{signal:new AbortController().signal},checkResourceLeaseControl:()=>null,waitTimerV1:async(ms:number)=>{events.push("wait");now+=ms;},verifyProvisional:async()=>{events.push("verify");checks++;return mode!=="changed";},lane:{recoverStorage:async()=>{events.push("recover");recoveries++;return mode==="relieved";}}};const wait=Function(...Object.keys(ports),code)(...Object.values(ports)) as (observation:unknown,minimum:number)=>Promise<boolean>;expect(await wait(row,4)).toBe(mode==="relieved");expect(checks).toBe(mode==="expired"?2:1);expect(recoveries).toBe(mode==="changed"?0:mode==="expired"?2:1);expect(events.slice(0,2)).toEqual(["wait","verify"]);expect(now).toBe(mode==="expired"?10:5);}
});

test("owned preflight lane shortfalls retry only after proven growth",async()=>{
 const rows=await Bun.file(new URL("./🧫️fixtures/lane-retry.json",import.meta.url)).json() as {name:string;device:string|null;grow:boolean;repeat:boolean;runs:number;recoveries:number;success:boolean}[];
 const {retryNativeBuildLaneStorageV1,NativeBuildStorageShortfallV1}=await import("../🟦️.ts"),db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("SELECT CASE WHEN ?1 = \"lane\" THEN 1 ELSE 0 END AS recoveries, CASE WHEN ?1 = \"lane\" AND ?2 THEN 2 ELSE 1 END AS runs, CASE WHEN ?1 = \"lane\" AND ?2 AND NOT ?3 THEN 1 ELSE 0 END AS success").get(row.device,Number(row.grow),Number(row.repeat)) as {runs:number;recoveries:number;success:number};const failure=new NativeBuildStorageShortfallV1(9029,"refused",row.device??undefined),events:string[]=[];let calls=0,growths=0;
 const result=await retryNativeBuildLaneStorageV1(async()=>{events.push("begin");try{if(++calls===1||row.repeat)throw failure;return "same-cut";}finally{events.push("settled");}},{signal:new AbortController().signal,laneDevice:()=>"lane",recover:async needed=>{expect(needed,row.name).toBe(9029);growths++;events.push("recover");return row.grow;}}).catch(error=>error);
 expect(calls,row.name).toBe(row.runs);expect(growths,row.name).toBe(row.recoveries);expect(result,row.name).toBe(row.success?"same-cut":failure);expect(calls,row.name).toBe(oracle.runs);expect(growths,row.name).toBe(oracle.recoveries);expect(Number(result==="same-cut"),row.name).toBe(oracle.success);if(growths)expect(events.indexOf("settled"),row.name).toBeLessThan(events.indexOf("recover"));
 }}finally{db.close();}
});

test("component storage retries reopen only the proven limiting scope",async()=>{
 const rows=await Bun.file(new URL("./🧫️fixtures/component-retry.json",import.meta.url)).json() as {name:string;kind:string;recover:boolean;reopen:boolean;backings:number}[];
 const {retryComponentBuildStorageV1,NativeBuildStorageShortfallV1}=await import("../🟦️.ts"),db=new Database(":memory:");
 try{for(const row of rows){const oracle=db.query("SELECT CASE WHEN ?1 = \"backing\" THEN 1 ELSE 0 END AS backings, CASE WHEN ?1 = \"lane\" OR (?1 = \"backing\" AND ?2) THEN 1 ELSE 0 END AS reopen").get(row.kind,Number(row.recover)) as {backings:number;reopen:number};const failure=row.kind==="other"?Error("unrelated"):new NativeBuildStorageShortfallV1(9029,"refused",row.kind==="lane"?"lane":undefined),events:string[]=[],inputs:(number|undefined)[]=[];let backings=0;
  const envelope=createScriptProcessEnvelope({version:1,owner:"fixture:storage-scope",maximumElapsedMilliseconds:0},{fixture:"component storage"},Date.now());
  const result=await withScriptProcessEnvelope(envelope,invocation=>{
   const control=createIssuedResourceControlV1(invocation,"fixture:storage",0);
   return retryComponentBuildStorageV1(async(_attempt,minimum)=>{
    inputs.push(minimum);events.push("begin");
    try{if(inputs.length===1)throw failure;return "same-cut";}finally{events.push("settled");}
   },{control,recoverBacking:async minimum=>{expect(minimum,row.name).toBe(9029);backings++;events.push("backing");return row.recover;}}).catch(error=>error);
  });
 expect(inputs,row.name).toEqual(row.reopen?[undefined,row.kind==="lane"?9029:undefined]:[undefined]);expect(backings,row.name).toBe(row.backings);expect(result,row.name).toBe(row.reopen?"same-cut":failure);expect(backings,row.name).toBe(oracle.backings);expect(Number(inputs.length===2),row.name).toBe(oracle.reopen);if(inputs.length===2)expect(events.indexOf("settled"),row.name).toBeLessThan(events.lastIndexOf("begin"));if(backings)expect(events.indexOf("settled"),row.name).toBeLessThan(events.indexOf("backing"));
 }
 const abort=new AbortController(),reason=Error("cancelled"),failure=new NativeBuildStorageShortfallV1(9029,"refused");let calls=0;
 const envelope=createScriptProcessEnvelope({version:1,owner:"fixture:storage-cancel",maximumElapsedMilliseconds:0},{fixture:"component storage"},Date.now());
 await withScriptProcessEnvelope(envelope,async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"fixture:storage",0,abort.signal);
  await expect(retryComponentBuildStorageV1(async()=>{calls++;throw failure;},{control,recoverBacking:async()=>{abort.abort(reason);return true;}})).rejects.toBe(reason);
 });
 expect(calls).toBe(1);
 }finally{db.close();}
});

test("a tracked storage refusal permits the same Original to reopen the lane",async()=>{
 const {retryComponentBuildStorageV1}=await import("../🟦️.ts");
 const envelope=createScriptProcessEnvelope({version:1,owner:"fixture:storage-reopen",maximumElapsedMilliseconds:0},{fixture:"component storage"},Date.now());
 const minimumFreeBytes=9_084_140_232;
 const failure=new NativeBuildStorageShortfallV1(minimumFreeBytes,"typed preflight refusal","lane");
 const attempts:(number|undefined)[]=[];
 using database=new Database(":memory:");
 const oracle=database.query("select null as initial, ? as reopened").get(minimumFreeBytes) as {initial:null;reopened:number};
 await withScriptProcessEnvelope(envelope,async invocation=>{
  const control=createIssuedResourceControlV1(invocation,"fixture:storage",0);
  const completed=await retryComponentBuildStorageV1((attempt,requested)=>withIssuedResourceOperationV1(attempt,async()=>{
   attempts.push(requested);
   if(attempts.length===1)throw failure;
   return "same Original";
  }),{control,recoverBacking:async()=>{throw Error("unexpected backing growth");}});
  expect(completed).toBe("same Original");
  expect(await withIssuedResourceOperationV1(control,async()=>true)).toBe(true);
 });
 expect(attempts).toEqual([oracle.initial??undefined,oracle.reopened]);
});

test("the real warden and generic full-disk wrappers preserve a runtime reserve refusal",async()=>{
 const {retryNativeBuildLaneStorageV1,NativeBuildReserveShortfallV1}=await import("../🟦️.ts"),{withEnospcReliefV1}=await import("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts"),{retryComponentPassWardenV1}=await import("../../../🧯️warden-retry/🟦️.ts");
 for(const device of [undefined,"lane"]){const failure=new NativeBuildReserveShortfallV1(3,4,device),signal=new AbortController().signal;let runs=0,reclaims=0,growths=0;
  const run=()=>retryComponentPassWardenV1(()=>withEnospcReliefV1(async()=>{runs++;throw failure;},async()=>{reclaims++;return 0;},{needBytes:1}),{signal,report:()=>{}});
  const result=await retryNativeBuildLaneStorageV1(run,{signal,laneDevice:()=>"lane",recover:async()=>{growths++;return true;}}).catch(error=>error);
  expect(result).toBe(failure);expect(reclaims).toBe(0);expect(growths).toBe(device?1:0);expect(runs).toBe(device?2:1);
 }
});

test("preflight same backing requires an independently healthy host",async()=>{
 const rows=await Bun.file(new URL("./🧫️fixtures/preflight-lane.json",import.meta.url)).json() as {name:string;facts:{laneDevice:string;homeDevice:string;hostDevice?:string;hostBytes:number;neededBytes:number;started:number;serial:boolean;mounts:{device:string;available:number}[]};device:string|null}[];
 const valid=new Ajv().compile(schema.definitions.LaneShortfall),db=new Database(":memory:");
 try{db.run("CREATE TABLE mount(device TEXT, available INTEGER)");for(const row of rows){const f=row.facts;db.run("DELETE FROM mount");for(const mount of f.mounts)db.run("INSERT INTO mount VALUES (?,?)",[mount.device,mount.available]);const expected=db.query("SELECT CASE WHEN ?1=1 AND ?2=0 AND (?3<>?4 OR (?5 IS NOT NULL AND ?5<>?3)) AND ?6>=?7 AND EXISTS(SELECT 1 FROM mount WHERE device=?3 AND available<?7) AND NOT EXISTS(SELECT 1 FROM mount WHERE device<>?3 AND available<?7) THEN ?3 ELSE NULL END AS device").get(Number(f.serial),f.started,f.laneDevice,f.homeDevice,f.hostDevice??null,f.hostBytes,f.neededBytes) as {device:string|null};expect(valid(f),row.name).toBe(true);expect(expected.device,row.name).toBe(row.device);expect(laneStorageShortfallDeviceV1(f)??null,row.name).toBe(row.device);}}finally{db.close();}
});

test("only a quiet owned lane that uniquely constrains the pass can request growth", () => {
  const valid = new Ajv().compile(schema.definitions.LaneShortfall), db = new Database(":memory:");
  db.run("CREATE TABLE mount(device TEXT, available INTEGER)");
  for (const hostBytes of [9, 10, 20]) for (const laneBytes of [9, 10, 20]) for (const otherBytes of [9, 10, 20]) for (const started of [0, 1]) for (const same of [false, true]) for(const serial of [false,true]) {
    const facts = { laneDevice: "lane", homeDevice: same ? "lane" : "home", hostBytes, neededBytes: 10, started, serial, mounts: [{ device: "lane", available: laneBytes }, { device: "other", available: otherBytes }] };
    expect(valid(facts)).toBe(true);
    db.run("DELETE FROM mount");
    for (const row of facts.mounts) db.run("INSERT INTO mount VALUES (?, ?)", [row.device, row.available]);
    const expected = db.query("SELECT CASE WHEN ? = 1 AND ? = 0 AND ? <> ? AND ? >= ? AND EXISTS (SELECT 1 FROM mount WHERE device = ? AND available < ?) AND NOT EXISTS (SELECT 1 FROM mount WHERE device <> ? AND available < ?) THEN ? ELSE NULL END AS device").get(Number(serial), started, facts.laneDevice, facts.homeDevice, hostBytes, 10, "lane", 10, "lane", 10, "lane") as {device: string | null};
    expect(laneStorageShortfallDeviceV1(facts) ?? null).toBe(expected.device);
  }
  db.close();
});

type World = { headroom: number; running: StorageRunV1[]; settled: Promise<void>[]; log: string[]; slept: number; reclaimed: number[]; clock: number; held: number; cancelled: boolean };
function world(over: Partial<World> = {}): World { return { headroom: 0, running: [], settled: [], log: [], slept: 0, reclaimed: [], clock: 0, held: 0, cancelled: false, ...over }; }
function ports(state: World, over: Partial<StorageGatePortsV1> & Pick<StorageGatePortsV1, "predictedBytes">): StorageGatePortsV1 {
  return { pass: "release-00-b1", measured: true, reserveBytes: 2 * GiB, headroom: () => state.headroom, running: () => state.running, settled: () => state.settled, hold: () => { state.held++; }, check: () => { if (state.cancelled) throw new Error("cancelled"); }, log: (line) => state.log.push(line), now: () => state.clock, sleep: async (ms) => { state.slept++; state.clock += ms; }, pollMilliseconds: 5, progressMilliseconds: 100, ...over };
}

test("the final storage refusal carries the attributed writer and exact required free space",async()=>{
 const state=world({headroom:5*GiB});let asked=0;
 try{await admitPassStorageV1(ports(state,{predictedBytes:8*GiB,laneShortfall:needed=>{asked=needed;return "lane";}}));throw Error("expected refusal");}
 catch(error){expect(error).toBeInstanceOf(NativeBuildStorageShortfallV1);expect((error as NativeBuildStorageShortfallV1).laneDevice).toBe("lane");expect((error as NativeBuildStorageShortfallV1).minimumFreeBytes).toBe(10*GiB);expect(asked).toBe(10*GiB);}
});

test("the gate laws are the ones of the Python model for every state of a generated grid, and the spec vectors hold", () => {
  expect(storageChargeBytesV1({ predictedBytes: 100, writtenBytes: 30 })).toBe(70);
  expect(storageChargeBytesV1({ predictedBytes: 100, writtenBytes: 130 })).toBe(0);
  expect(storageGateV1({ headroomBytes: 10, reserveBytes: 2, predictedBytes: 8, running: [] })).toEqual({ admitted: true, neededBytes: 10, chargedBytes: 0, freeBytes: 10, shortBytes: 0 });
  expect(storageGateV1({ headroomBytes: 10, reserveBytes: 2, predictedBytes: 9, running: [{ id: "a", predictedBytes: 5, writtenBytes: 1 }] })).toEqual({ admitted: false, neededBytes: 11, chargedBytes: 4, freeBytes: 6, shortBytes: 5 });
  const cases: unknown[] = [];
  for (const headroom of [-5, -1, 0, 1, 7, 10, 29, 40, 60, 100]) for (const reserve of [0, 2]) for (const predicted of [0, 8, 30, 60]) for (const running of [[], [{ id: "a", predicted: 50, written: 0 }], [{ id: "a", predicted: 50, written: 50 }, { id: "b", predicted: 20, written: 30 }], [{ id: "a", predicted: 50, written: 20 }, { id: "b", predicted: 20, written: 5 }, { id: "c", predicted: 10, written: 10 }]]) cases.push({ kind: "gate", headroom, reserve, predicted, running });
  for (const rows of [null, [], [40], [30, 50], [10, 20, 30, 40, 100], [7, 7, 7]]) for (const measured of [true, false]) cases.push({ kind: "learned", rows, bytes: 99, measured });
  cases.push({ kind: "additions", present: ["a", "b"], identities: ["b", "c", "d"] }, { kind: "additions", present: [], identities: ["x"] });
  const expected = python(cases.map((row: any) => row.kind === "gate" ? { ...row, running: row.running.map((r: any) => ({ id: r.id, predicted: r.predicted, written: r.written })) } : row));
  expect(cases.length).toBeGreaterThan(280);
  cases.forEach((row: any, index) => {
    const answer = expected[index] as any;
    if (row.kind === "gate") expect(storageGateV1({ headroomBytes: row.headroom, reserveBytes: row.reserve, predictedBytes: row.predicted, running: row.running.map((r: any) => ({ id: r.id, predictedBytes: r.predicted, writtenBytes: r.written })) }), JSON.stringify(row)).toEqual(answer);
    else if (row.kind === "learned") expect(learnedBatchBytesV1({ bytes: row.bytes, measured: row.measured }, row.rows ?? undefined), JSON.stringify(row)).toEqual(answer);
    else { const present = new Set<string>(row.present); expect({ added: [...batchAdditionsV1(new Set<string>(row.identities), present)].sort(), present: [...present].sort() }).toEqual(answer); }
  });
});

test("the play case: a second pass starts while the first runs because only what the first still has to write is charged, not its whole prediction", async () => {
  const state = world({ headroom: 47.7 * GiB, running: [{ id: "release-00-b0", predictedBytes: 51.3 * GiB, writtenBytes: 33.7 * GiB }] });
  const old = 47.7 * GiB - 51.3 * GiB;
  expect(old).toBeLessThan(24 * GiB);
  const gate = await admitPassStorageV1(ports(state, { predictedBytes: 24 * GiB }));
  expect(gate.admitted).toBe(true);
  expect(gate.chargedBytes).toBeCloseTo(17.6 * GiB, -6);
  expect(state.slept).toBe(0);
  expect(state.held).toBe(1);
  expect(state.log).toEqual([]);
});

test("fresh mount headroom is reread before waiting for a previous reclaim", async () => {
  const row = scenarios.staleMountedAvailability;
  const predicted = row.predictedMiB * MiB, reserve = row.reserveMiB * MiB;
  const state = world({ headroom: row.reportedMiB * MiB, settled: [new Promise(() => undefined)] });
  const [before, after] = python([row.reportedMiB, row.reconciledMiB].map(headroom => ({ kind: "gate", headroom: headroom * MiB, reserve, predicted, running: [] }))) as { admitted: boolean }[];
  expect(before!.admitted).toBe(false);
  expect(after!.admitted).toBe(true);
  let reads = 0;
  const gate = await admitPassStorageV1(ports(state, {
    predictedBytes: predicted, reserveBytes: reserve,
    headroom: () => reads++ === 0 ? row.reportedMiB * MiB : row.reconciledMiB * MiB,
    sleep: async () => { throw Error("storage waited on a reclaim with sufficient reconciled space"); },
  }));
  expect(gate).toEqual(after as typeof gate);
  expect(state.held).toBe(1);
});

test("written bytes are charged once: a pass that wrote its whole prediction charges nothing, one that wrote more never charges below zero", async () => {
  for (const written of [60 * GiB, 80 * GiB]) {
    const state = world({ headroom: 30 * GiB, running: [{ id: "release-00-b0", predictedBytes: 60 * GiB, writtenBytes: written }] });
    const gate = await admitPassStorageV1(ports(state, { predictedBytes: 20 * GiB }));
    expect(gate.chargedBytes).toBe(0);
    expect(gate.freeBytes).toBe(30 * GiB);
  }
});

test("a pass the room cannot hold parks, says needed, charged, free and what releases it in English and German, and resumes when the running pass settles", async () => {
  const state = world({ headroom: 30 * GiB, running: [{ id: "release-00-b0", predictedBytes: 50 * GiB, writtenBytes: 10 * GiB }] });
  let settle = (): void => undefined;
  state.settled = [new Promise<void>((accept) => { settle = accept; })];
  const waiting = admitPassStorageV1(ports(state, { predictedBytes: 8 * GiB, sleep: async (ms) => { state.slept++; state.clock += ms; await new Promise((accept) => setTimeout(accept, 2)); if (state.slept === 3) { state.running = []; state.headroom = 52 * GiB; state.settled = []; settle(); } } }));
  const gate = await waiting;
  expect(gate.admitted).toBe(true);
  expect(state.slept).toBeGreaterThanOrEqual(3);
  expect(state.held).toBe(1);
  expect(state.log.length).toBeGreaterThanOrEqual(1);
  const line = state.log[0]!;
  expect(line).toContain("release-00-b1 waits for storage: it needs 10240 MiB (8192 MiB still to write + 2048 MiB reserve), -10240 MiB are free after 40960 MiB are charged to 1 running pass(es)");
  expect(line).toContain("(10240 MiB so far)");
  expect(line).toContain("it starts when 20480 MiB more are free");
  expect(line).toContain("release-00-b1 wartet auf Speicher: es braucht 10240 MiB (8192 MiB noch zu schreiben + 2048 MiB Reserve)");
  expect(describeStorageGateV1("waiting", { pass: "p", needed: 1, predicted: 1, reserve: 1, free: 1, charged: 1, short: 1, running: 1, written: 1, unmeasured: 1 })).toContain("unmeasured units estimated by kind");
});

test("the wait line is printed once per progress interval, not at every poll, and cancellation ends a parked wait", async () => {
  const state = world({ headroom: 5 * GiB, running: [{ id: "release-00-b0", predictedBytes: 50 * GiB, writtenBytes: 0 }] });
  state.settled = [new Promise<void>(() => undefined)];
  let sleeps = 0;
  const parked = admitPassStorageV1(ports(state, { predictedBytes: 8 * GiB, progressMilliseconds: 50, pollMilliseconds: 10, sleep: async (ms) => { sleeps++; state.clock += ms; await new Promise((accept) => setTimeout(accept, 1)); if (sleeps === 30) state.cancelled = true; } }));
  await expect(parked).rejects.toThrow("cancelled");
  expect(state.log.length).toBe(Math.floor(29 * 10 / 50) + 1);
  expect(state.held).toBe(0);
});




test("a refusal states why, and a pass the room holds is admitted at once without any wait line", async () => {
  const state = world({ headroom: 10 * GiB });
  const refusal = admitPassStorageV1(ports(state, { predictedBytes: 40 * GiB }));
  await expect(refusal).rejects.toThrow(/Native build storage refused.*Speicher des Native-Builds abgelehnt/su);
  await expect(refusal).rejects.toMatchObject({ minimumFreeBytes: 42 * GiB });
  const fits = world({ headroom: 50 * GiB });
  expect((await admitPassStorageV1(ports(fits, { predictedBytes: 40 * GiB }))).admitted).toBe(true);
  expect(fits.log).toEqual([]);
});

test("a later batch of the shared build directory adds only the units no earlier batch accounted: the increment is its own units, the shared dependencies are counted once", () => {
  const vector = JSON.parse(JSON.stringify(fixture.batches));
  const whole = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 1_000_000, vector.footprints)[0]!;
  const split = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 460, vector.footprints);
  expect(split.map((row) => row.bytes)).toEqual([450, 565]);
  const present = new Set<string>();
  const increments = componentBatchesV1(vector.pass, vector.graph, new Map(Object.entries(vector.histories.warm)) as never, 460, vector.footprints, present);
  expect(increments.map((row) => row.pass.id)).toEqual(["release-00-b0", "release-00-b1"]);
  expect(increments[0]!.bytes).toBe(450);
  expect(increments[1]!.bytes).toBe(whole.bytes - 450);
  expect(increments.reduce((sum, row) => sum + row.bytes, 0)).toBe(whole.bytes);
  expect(present.size).toBeGreaterThan(0);
});

test("the growth ledger raises but never discounts the computed footprint; torn lines and non-positive rows are ignored", () => {
  const root = scratch();
  try {
    const pass = { profile: "release", target: "wasm32-wasip2", packages: [{ name: "b" }, { name: "a" }] };
    const key = storageGrowthKeyV1(pass);
    expect(key).toBe("release|wasm32-wasip2|a,b");
    expect(readStorageGrowthV1(root).size).toBe(0);
    recordStorageGrowthV1(root, key, 0, 1);
    recordStorageGrowthV1(root, key, 30 * GiB, 2);
    writeFileSync(join(root, policy.ledgerFile), `{"v":1,"key":"${key}","bytes":${30 * GiB},"atMs":2}\n{"v":1,"key":"torn`, { flag: "w" });
    recordStorageGrowthV1(root, key, 36 * GiB, 3);
    const rows = readStorageGrowthV1(root).get(key)!;
    expect(rows).toEqual([30 * GiB]);
    recordStorageGrowthV1(root, key, 40 * GiB, 4);
    const both = readStorageGrowthV1(root).get(key)!;
    expect(learnedBatchBytesV1({ bytes: 51 * GiB, measured: false }, rows)).toEqual({ bytes: 51 * GiB, measured: false });
    expect(learnedBatchBytesV1({ bytes: 51 * GiB, measured: false }, both)).toEqual({ bytes: 51 * GiB, measured: false });
    expect(learnedBatchBytesV1({ bytes: 10 * GiB, measured: false }, both).bytes).toBeGreaterThan(10 * GiB);
  } finally { rmSync(root, { recursive: true, force: true }); }
});

test("unverified old output never reduces a batch prediction", () => {
  const validate = new Ajv({strict:true}).compile({...schema, $ref:"#/definitions/UnverifiedPresentCase"});
  const driver = readFileSync(new URL("../../🟦️.ts", import.meta.url), "utf8");
  expect(driver).toContain("retainedBatchBytesV1(row, retainedContext, retained.ledger.attempt, observeRetainedFileV1)");
  expect(driver).not.toContain("batches = planned;");
  expect(driver).not.toContain("creditPresentBytesV1");
  for (const row of scenarios.unverifiedPresent) {
    expect(validate(row)).toBe(true);
    const facts = {headroomBytes:row.headroomMiB*MiB,reserveBytes:row.reserveMiB*MiB,predictedBytes:row.predictedMiB*MiB,running:[]};
    const independent = python([{kind:"gate",headroom:facts.headroomBytes,reserve:facts.reserveBytes,predicted:facts.predictedBytes,running:[]}])[0];
    const result = storageGateV1(facts);
    expect(independent).toEqual(result);
    expect(result.admitted).toBe(row.admitted);
  }
});


test("unmeasured units are estimated by the median of their kind, so a heavy-tailed pool of crates does not inflate a build of a thousand small ones, and the Python model agrees", () => {
  const vector = JSON.parse(JSON.stringify(fixture.batches).replaceAll("path+file:///w", "path+" + pathToFileURL(resolve("/w")).href)), pool = scenarios.poolEstimate;
  const model = python([{ kind: "estimate", pool: [90, 100, ...pool.library] }])[0] as { median: number; p95: number };
  expect(model.median).toBe(pool.expectedMedian);
  expect(model.p95).toBe(pool.expectedP95);
  const rows = pool.library.map((outputBytes) => ({ v: 1, key: "other@other|wasm32-wasip2|release|lib", peakRssBytes: 1, outputBytes, wallMs: 1, cpuMs: 1, remainingMs: 0, atMs: 1 }));
  const history = new Map(Object.entries({ ...vector.histories.warm, "other@other|wasm32-wasip2|release|lib": rows })) as never;
  const bytes = (poolQuantile: number) => componentBatchesV1(vector.pass, vector.graph, history, 1_000_000, { ...vector.footprints, poolQuantile })[0]!.bytes;
  expect(NATIVE_BUILD_DRIVER_POLICY_V1.unitFootprintPoolQuantile).toBe(pool.poolQuantile);
  expect(bytes(pool.poolQuantile)).toBe(615 - 95 + model.median);
  expect(bytes(0.95)).toBe(615 - 95 + model.p95);
  expect(bytes(pool.poolQuantile)).toBeLessThan(bytes(0.95));
});


test("each distinct write mount bounds the corrected root and host headroom",()=>{
 const validate=new Ajv({strict:true}).compile({...schema,$ref:"#/definitions/MountHeadroomCase"});
 for(const row of scenarios.mountHeadroom){
  expect(validate(row)).toBe(true);
  const expected=python([{kind:"mount",...row}])[0];
  expect(mountHeadroomV1(row.rootDevice,row.rootBytes,row.hostBytes,row.mounts)).toBe(row.expected);
  expect(expected).toBe(row.expected);
 }
});

test("write mounts resolve missing leaves and measure each device once",()=>{
 const paths=new Map([["/", "home"],["/root", "home"],["/lane", "lane"],["/lane/build", "lane"]]),reads:string[]=[];
 const result=measureWriteMountsV1("home",["/lane/build/missing","/lane/target","/root/report"],path=>{const dev=paths.get(path);return dev===undefined?undefined:{dev};},path=>{reads.push(path);return 3;});
 expect(result).toEqual([{device:"lane",available:3,path:"/lane/build"}]);expect(reads).toEqual(["/lane/build"]);
 expect(()=>measureWriteMountsV1("home",["/missing"],()=>undefined,()=>0)).toThrow("existing-write-mount-ancestor-required");
});


test("confirmed in-flight reserve refusal retains measured facts and ENOSPC semantics", async () => {
  const rows = await Bun.file(new URL("./🧫️fixtures/reserve.json", import.meta.url)).json() as {name:string;initial:number;confirmed:number;reserve:number;refused:boolean;confirms:number}[];
  const schema = await Bun.file(new URL("./🧫️fixtures/reserve.schema.json", import.meta.url)).json();
  expect(new Ajv({strict:true}).validate(schema,rows)).toBe(true);
  const { nativeBuildStorageFloorV1, NativeBuildReserveShortfallV1 } = await import("../🟦️.ts");
  const db = new Database(":memory:");
  try {
    for (const row of rows) {
      const expected = db.query("SELECT CASE WHEN ? < ? AND ? < ? THEN 1 ELSE 0 END AS refused, CASE WHEN ? < ? THEN 1 ELSE 0 END AS confirms").get(row.initial,row.reserve,row.confirmed,row.reserve,row.initial,row.reserve) as {refused:number;confirms:number};
      let confirms=0;
      const error=nativeBuildStorageFloorV1(row.initial,row.reserve,()=>{confirms++;return row.confirmed;});
      expect(Boolean(error),row.name).toBe(row.refused);expect(Number(Boolean(error)),row.name).toBe(expected.refused);
      expect(confirms,row.name).toBe(row.confirms);expect(confirms,row.name).toBe(expected.confirms);
      if(error){expect(error).toBeInstanceOf(NativeBuildReserveShortfallV1);expect(error.code).toBe("ENOSPC");expect(error.availableBytes).toBe(row.confirmed);expect(error.reserveBytes).toBe(row.reserve);}
    }
  } finally { db.close(); }
});

test("a refusal names the tightest write mount in both languages, and says nothing of one when the port knows none",async()=>{
 const state=world({headroom:96*MiB}),refuse=(over:Partial<StorageGatePortsV1>={})=>admitPassStorageV1(ports(state,{predictedBytes:3*GiB,...over}));
 await expect(refuse({limit:()=>({mount:"/cache/b/l/m",freeBytes:96*MiB})})).rejects.toThrow(/96 MiB remain.*the tightest write mount is \/cache\/b\/l\/m with 96 MiB free.*Speicher des Native-Builds abgelehnt.*der engste Schreib-Mount ist \/cache\/b\/l\/m mit 96 MiB frei/su);
 await expect(refuse()).rejects.not.toThrow(/tightest write mount/u);
});

test("production pass supplies every required storage port",()=>{
 const parse=(url:URL)=>ts.createSourceFile(url.pathname,readFileSync(url,"utf8"),ts.ScriptTarget.Latest,true),gate=parse(new URL("../🟦️.ts",import.meta.url)),driver=parse(new URL("../../🟦️.ts",import.meta.url));
 const alias=gate.statements.find(row=>ts.isTypeAliasDeclaration(row)&&row.name.text==="StorageGatePortsV1");
 if(!alias||!ts.isTypeAliasDeclaration(alias)||!ts.isTypeReferenceNode(alias.type)||!alias.type.typeArguments?.[0]||!ts.isTypeLiteralNode(alias.type.typeArguments[0]))throw Error("Storage gate port contract missing");
 const required=alias.type.typeArguments[0].members.filter(member=>!member.questionToken&&member.name&&ts.isIdentifier(member.name)).map(member=>(member.name as ts.Identifier).text);
 const calls:ts.CallExpression[]=[];const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&ts.isIdentifier(node.expression)&&node.expression.text==="admitPassStorageV1")calls.push(node);ts.forEachChild(node,visit);};visit(driver);
 expect(calls).toHaveLength(1);const arg=calls[0]!.arguments[0];if(!arg||!ts.isObjectLiteralExpression(arg))throw Error("Production storage ports missing");
 const supplied=new Set(arg.properties.flatMap(row=>ts.isPropertyAssignment(row)||ts.isShorthandPropertyAssignment(row)?ts.isIdentifier(row.name)?[row.name.text]:[]:[]));
 expect(required.filter(name=>!supplied.has(name))).toEqual([]);
});
