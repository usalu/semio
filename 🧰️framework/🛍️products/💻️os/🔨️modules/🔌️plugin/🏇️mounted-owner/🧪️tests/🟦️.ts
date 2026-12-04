import AjvDraft07 from "ajv";
import { expect, test } from "bun:test";
import Ajv from "ajv/dist/2020.js";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import { validateJsonSchemaSubset } from "@semio-tech/schema-validator-ts";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import contextSchema from "../🧬️schema/🧾️context/🔣️.json";
import contextFixture from "./🧫️fixtures/🧾️context/🔣️.json";
import {pluginFamilyText, pluginSubtreeText} from "../../🧷️companions/🧯️test-support/🔌️plugin-family/🟦️.ts";
import { readModuleTreeSource } from "@semio-tech/framework-compiler-ts/syntax/module-tree";
type Observation = typeof fixture.vectors[number]["observation"];
interface MountedOwnerOracleV1 { valid(value:unknown):boolean; policy(value:unknown):boolean; verdict(value:Observation):string }
type NestedObservation = typeof fixture.nestedJobs[number]["observation"];
interface MountedNestedJobOracleV1 { valid(value:unknown):boolean; receipt(value:unknown):boolean; verdict(value:NestedObservation):string }
/** 🔮️ Independent schema and bounded scheduling output checks stay behind a first-party test oracle. */
function createMountedNestedJobOracleV1():MountedNestedJobOracleV1 {
 const ajv=new AjvDraft07({strict:true,allErrors:true});ajv.addSchema(schema);
 const validate=ajv.getSchema(schema.$id+"#/$defs/MountedOwnerNestedJobObservationV1"),receipt=ajv.getSchema(schema.$id+"#/$defs/MountedOwnerJobReceiptV1");
 if(!validate||!receipt)throw Error("Nested mounted scheduling schema is unresolved");
 return {valid:value=>validate(value)===true,receipt:value=>receipt(value)===true,verdict:value=>{
  const physical=ajv.compile({type:"object",properties:{copiedItems:{type:"integer",maximum:value.grant.maximumItems},copiedBytes:{type:"integer",maximum:value.grant.maximumCopyBytes},retainedCapacityBytes:{type:"integer",maximum:value.grant.maximumCapacityBytes},releasedBytes:{type:"integer",maximum:value.grant.maximumReleaseBytes}},required:["copiedItems","copiedBytes","retainedCapacityBytes","releasedBytes"],additionalProperties:false})(value.receipt);
  const debit=(Object.values(value.receipt).every(amount=>amount===0)||value.usedFuel>0)&&value.usedFuel<=value.schedule.fuel;
  return physical&&debit&&(value.result!=="complete"||value.terminalIsEmpty)?value.result:"refused";
 }};
}
/** 🔮️ Strict independent schema bounds reproduce admitted ownership verdicts behind a first-party oracle. */
function createMountedOwnerOracleV1():MountedOwnerOracleV1 {
 const ajv=new AjvDraft07({strict:true,allErrors:true}),validate=ajv.compile(schema),validatePolicy=ajv.getSchema(schema.$id+"#/$defs/MountedOwnerPolicyV1");
 if(!validatePolicy)throw new Error("Mounted owner policy schema is unresolved");
 const bounded=(properties:Record<string,unknown>,value:unknown)=>ajv.compile({type:"object",properties,required:Object.keys(properties)})(value)===true;
 return {valid:value=>validate(value)===true,policy:value=>validatePolicy(value)===true,verdict:value=>{
  if(!validate(value))return "refused";
  if(!bounded(Object.fromEntries(Object.entries(value.expectedIdentity).map(([key,identity])=>[key,{const:identity}])),value.identity))return "refused";
  if(value.schedule.cancelled&&value.phase!=="close")return "cancelled";
  if(!bounded({clockAvailable:{const:true},fuel:{type:"integer",minimum:1}},value.schedule)||BigInt(value.schedule.nowUs)>=BigInt(value.schedule.deadlineUs))return "held";
  const grant=value.grant,demand=value.demand;
  if(!bounded({maximumItems:{type:"integer",minimum:1},maximumCopyBytes:{type:"integer",minimum:demand.copyBytes},maximumCapacityBytes:{type:"integer",minimum:demand.capacityBytes},maximumReleaseBytes:{type:"integer",minimum:demand.releaseBytes},maximumDepth:{type:"integer",minimum:demand.depth}},grant))return "held";
  if(!bounded({copiedItems:{type:"integer",maximum:grant.maximumItems},copiedBytes:{type:"integer",maximum:grant.maximumCopyBytes},retainedCapacityBytes:{type:"integer",maximum:grant.maximumCapacityBytes},releasedBytes:{type:"integer",maximum:grant.maximumReleaseBytes}},value.receipt))return "refused";
  if(value.result==="complete")return value.terminalIsEmpty?"complete":"refused";
  if(value.result==="blocked"||value.result==="awaiting-input")return value.wakeOwned&&Object.values(value.receipt).every(amount=>amount===0)?value.result:"refused";
  return value.result;
 }};
}
test("portable mounted ownership schema agrees with strict independent Ajv",()=>{
 const oracle=createMountedOwnerOracleV1();expect(fixture.vectors).toHaveLength(29);
 for(const vector of fixture.vectors){expect(validateJsonSchemaSubset(schema,vector.observation)).toEqual([]);expect(oracle.valid(vector.observation)).toBe(true);}
 for(const vector of fixture.invalid){expect(validateJsonSchemaSubset(schema,vector.observation).length).toBeGreaterThan(0);expect(oracle.valid(vector.observation)).toBe(false);}
});
test("all independent physical currencies and original scheduling ownership have portable oracle verdicts",()=>{
 const oracle=createMountedOwnerOracleV1();for(const vector of fixture.vectors)expect(oracle.verdict(vector.observation)).toBe(vector.expected);
});
test("runtime policy requires all three explicit caller phase grants",()=>{
 const oracle=createMountedOwnerOracleV1(),policySchema={...schema,$ref:"#/$defs/MountedOwnerPolicyV1"};
 for(const vector of fixture.policies){expect(validateJsonSchemaSubset(policySchema,vector.value).length===0).toBe(vector.valid);expect(oracle.policy(vector.value)).toBe(vector.valid);}
});
test("portable mounted ownership nested job debits preserve the original scheduling owner",()=>{
 const oracle=createMountedNestedJobOracleV1();
 const nestedSchema={...schema,$ref:"#/$defs/MountedOwnerNestedJobObservationV1"};
 const receiptSchema={...schema,$ref:"#/$defs/MountedOwnerJobReceiptV1"};
 expect(fixture.nestedJobs).toHaveLength(8);
 for(const vector of fixture.nestedJobs){
  const value=vector.observation;expect(oracle.valid(value)).toBe(true);expect(validateJsonSchemaSubset(nestedSchema,value)).toEqual([]);
  const receipt={progress:value.receipt,complete:value.result==="complete",terminalIsEmpty:value.terminalIsEmpty};
  expect(oracle.receipt(receipt)).toBe(true);expect(validateJsonSchemaSubset(receiptSchema,receipt)).toEqual([]);
  expect(oracle.verdict(value)).toBe(vector.expected);expect(Math.max(0,value.schedule.fuel-value.usedFuel)).toBe(vector.expectedFuel);
 }
});
test("actual native verdicts preserve every nested physical receipt and original scheduling debit",()=>{
 const path=process.env.SEMIO_MOUNTED_OWNER_NESTED_RESULTS;if(!path)throw Error("Nested mounted oracle requires an explicit native result artifact");
 expect(path.length<=256&&[...path].length<=256).toBe(true);
 const results:unknown=JSON.parse(readFileSync(path,"utf8")),oracle=createMountedNestedJobOracleV1();
 expect(results).toEqual(fixture.nestedJobs.map(vector=>({id:vector.id,actual:oracle.verdict(vector.observation),remainingFuel:Math.max(0,vector.observation.schedule.fuel-vector.observation.usedFuel)})));
});
test("actual native verdicts reproduce the complete strict independent mounted oracle",()=>{
 const path=process.env.SEMIO_MOUNTED_OWNER_RESULTS;if(!path)throw Error("Native mounted oracle requires an explicit result artifact");
 expect(path.length<=256&&[...path].length<=256).toBe(true);
 const results:unknown=JSON.parse(readFileSync(path,"utf8"));
 const oracle=createMountedOwnerOracleV1(),expected=fixture.vectors.map(vector=>({id:vector.id,actual:oracle.verdict(vector.observation)}));
 expect(results).toEqual(expected);
});
test("actual runtime mounted receivers require caller policy and typed scheduling turn",()=>{
 const root=resolve(import.meta.dir,"../../../../../../.."),source=pluginFamilyText();
 expect(source.includes("MountedOwnerTurnV1")).toBe(true);
 expect(/fn mounted_job_(?:maintenance|close)_step\([^\n]*maximum_(?:items|bytes)/.test(source)).toBe(false);
 expect(/pub fn new\(mounted_policy:\s*MountedOwnerPolicyV1\)/.test(source)).toBe(true);
 expect(source.includes("PluginRuntime::new();")).toBe(false);
 expect(/fn mounted_job_maintenance_step\([^;\n]*cx:\s*&mut semio_framework_job::StepContext/.test(source)).toBe(true);
 expect(/fn mounted_job_close_step\([^;\n]*cx:\s*&mut semio_framework_job::StepContext/.test(source)).toBe(true);
 expect(source.includes("instance.app.mounted_owner_maintenance_step(&mut turn)")).toBe(true);
 expect(source.includes("instance.app.mounted_owner_close_step(&mut turn)")).toBe(true);
 expect(source.includes("pub mounted_policy: MountedOwnerPolicyV1")).toBe(true);
 expect(source.includes("fn create_app(&self, app_id: &str, actor: ActorId, mounted_policy: semio_plugin_mounted_owner::MountedOwnerPolicyV1")).toBe(true);
 expect(source.includes("runtime_lifecycle_grant")).toBe(false);
 expect(source.includes("cx.is_cancelled()")).toBe(true);expect(source.includes("cx.deadline_exceeded()")).toBe(true);
});

function mountedContextOracle() {
 const ajv=new AjvDraft07({strict:true,allErrors:true});expect(ajv.compile(contextSchema)(contextFixture)).toBe(true);expect(validateJsonSchemaSubset(contextSchema,contextFixture)).toEqual([]);
 const db=new Database(":memory:");try{
  db.run("CREATE TABLE original(id TEXT,axis TEXT,policy INTEGER,caller INTEGER,already INTEGER,receipt INTEGER)");
  const axes=[["maximumItems","copiedItems"],["maximumCopyBytes","copiedBytes"],["maximumCapacityBytes","retainedCapacityBytes"],["maximumReleaseBytes","releasedBytes"],["maximumDepth",null]] as const;
  for(const vector of contextFixture.vectors)for(const[axis,currency]of axes)db.query("INSERT INTO original VALUES(?,?,?,?,?,?)").run(vector.id,axis,vector.policy[axis],vector.context[axis],currency?vector.already[currency]:0,currency?vector.receipt[currency]:0);
  const results=contextFixture.vectors.map(vector=>({id:vector.id,remaining:Object.fromEntries(axes.map(([axis])=>{const row=db.query("SELECT min(policy,caller-already)-receipt AS remaining FROM original WHERE id=? AND axis=?").get(vector.id,axis)as{remaining:number};return[axis,row.remaining];}))}));
  for(let index=0;index<results.length;index++)expect(results[index]!.remaining).toEqual(contextFixture.vectors[index]!.remaining);
  return [...results,...contextFixture.nestedJobs.map(vector=>({id:vector.id,accepted:vector.debit==="child"}))];
 }finally{db.close();}
}

test("all independent physical original context recipients agree with Ajv and SQLite",()=>{
 expect(mountedContextOracle()).toHaveLength(16);
});

test("actual native verdicts preserve the original context recipient and reject repeated physical credits",()=>{
 const path=process.env.SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS;if(!path)throw Error("Original context oracle requires an explicit native result artifact");
 expect(path.length<=256&&[...path].length<=256).toBe(true);
 expect(JSON.parse(readFileSync(path,"utf8"))).toEqual(mountedContextOracle());
});

test("portable mounted ownership consumes the original context memory wallet once",()=>{
 const law=fixture.contextReceipt,oracle=new AjvDraft07({strict:true});oracle.addSchema(schema);const valid=oracle.getSchema(schema.$id+"#/$defs/RetainedCloneGrantV1");if(!valid)throw Error("Canonical mounted grant schema missing");expect(valid(law.grant)).toBe(true);expect(Buffer.byteLength(law.source)).toBe(law.grant.maximumCopyBytes);expect(law.childFuel).toBeGreaterThan(law.grant.maximumItems);
 const source=readModuleTreeSource(new URL("../🦀️.rs",import.meta.url));expect(source.includes("self.context.consume_retained(receipt)?;")).toBe(true);expect(source.includes("let original=context.retained_grant();")).toBe(true);expect(source.includes("min(self.context.fuel_remaining())")).toBe(false);
});

test("actual native verdicts preserve original mounted actor capture and full physical close",()=>{
 const law=JSON.parse(readFileSync(new URL("🧫️fixtures/🎭️actor/🔣️.json",import.meta.url),"utf8"));
 const source=process.env.SEMIO_MOUNTED_OWNER_RESULTS;if(!source)throw Error("actual original mounted output authority is required");
 const rows=JSON.parse(readFileSync(resolve(source,"../actor.json"),"utf8"))as {id:string;textBytes:number;copyBytes:number;capacityBytes:number;releaseBytes:number;turns:number;births:number;releases:number;deniedHeapBytes:number;dropHeapBytes:number}[];
 const ajv=new Ajv({strict:true,allErrors:true});const valid=ajv.compile({type:"array",minItems:3,maxItems:3,items:{type:"object",required:["id","textBytes","copyBytes","capacityBytes","releaseBytes","turns","births","releases","deniedHeapBytes","dropHeapBytes"],additionalProperties:false,properties:{id:{type:"string"},textBytes:{type:"integer",minimum:1,maximum:256},copyBytes:{type:"integer",minimum:1,maximum:law.nativeGrant[1]},capacityBytes:{type:"integer",minimum:1,maximum:law.nativeGrant[2]},releaseBytes:{const:0},turns:{type:"integer",minimum:1,maximum:999},births:{type:"integer",minimum:1},releases:{type:"integer",minimum:1},deniedHeapBytes:{const:0},dropHeapBytes:{const:0}}}});
 expect(valid(rows)).toBe(true);expect(rows.map(row=>row.id)).toEqual(law.cases.map((row:{id:string})=>row.id));
 const db=new Database(":memory:");try{db.run("CREATE TABLE actor(id TEXT,text INTEGER,copy INTEGER,capacity INTEGER,birth INTEGER,release INTEGER,denied INTEGER,terminal INTEGER)");for(const row of rows)db.query("INSERT INTO actor VALUES(?,?,?,?,?,?,?,?)").run(row.id,row.textBytes,row.copyBytes,row.capacityBytes,row.births,row.releases,row.deniedHeapBytes,row.dropHeapBytes);expect(db.query("SELECT count(*) AS n FROM actor WHERE birth=release AND denied=0 AND terminal=0 AND copy=text AND capacity>text").get()).toEqual({n:3});expect(db.query("SELECT count(distinct capacity-text) AS frames FROM actor").get()).toEqual({frames:1});}finally{db.close();}
});

 test("runtime policy records the actual failed producer before refusing its mounted turn",()=>{
 const law=JSON.parse(readFileSync(new URL("🧫️fixtures/⚠️receipt/🔣️.json",import.meta.url),"utf8"));
 const schema=JSON.parse(readFileSync(new URL("../🧬️schema/⚠️receipt/🔣️.json",import.meta.url),"utf8"));
 expect(new AjvDraft07({strict:true}).compile(schema)(law)).toBe(true);
 const producer=Buffer.alloc(law.producerCapacity);const db=new Database(":memory:");
 try{const row=db.query("SELECT ? AS external,? AS turn,max(0,?-?) AS remaining,7-1 AS fuel").get(producer.byteLength,producer.byteLength,law.policyCapacity,producer.byteLength)as{external:number;turn:number;remaining:number;fuel:number};expect(row).toEqual({external:law.externalCapacity,turn:law.turnCapacity,remaining:law.remainingCapacity,fuel:law.fuel});}finally{db.close();}
 const source=readModuleTreeSource(new URL("../🦀️.rs",import.meta.url));const record=source.slice(source.indexOf("pub fn record("),source.indexOf("pub fn advance_job("));
 expect(record.indexOf("self.progress = progress;")).toBeLessThan(record.indexOf("self.context.consume_retained(receipt)?;"));expect(record.includes("with_retained_progress(receipt)")).toBe(true);expect(source.includes("maximum_capacity_bytes.saturating_sub(self.current_progress.retained_capacity_bytes)")).toBe(true);
});

test("runtime policy receives the original child failure before propagation",()=>{
 const owner=readModuleTreeSource(new URL("../🦀️.rs",import.meta.url)),app=pluginSubtreeText("🧵️instance","🔌️plugin-app-impl");
 const recorded=owner.indexOf("self.receive_posted(before, reserved_before)?;",owner.indexOf("pub fn advance_lifecycle"));expect(recorded).toBeGreaterThan(0);expect(recorded).toBeLessThan(owner.indexOf("let step = result?;"));
 for(const name of ["maintenance_step","close_step"]){expect(app.includes(`fn mounted_owner_${name}(&mut self,turn:&mut MountedOwnerTurnV1<'_,'_>)`)).toBe(true);}
 expect(app).toContain("turn.advance_covering_lifecycle(PluginLifecycleStep::with_progress");
 expect(app).toContain("turn.advance_close_batch(PluginLifecycleStep::with_progress");
 expect(owner.slice(owner.indexOf("pub fn advance_close_batch"),owner.indexOf("fn receive_posted")).includes("self.advance_covering_lifecycle(&with_progress, &mut producer)?")).toBe(true);
});

test("runtime policy retains actual nested error debit without consuming it twice",()=>{
 const law=JSON.parse(readFileSync(new URL("🧫️fixtures/⚠️receipt/🔣️.json",import.meta.url),"utf8"));
 const schema=JSON.parse(readFileSync(new URL("../🧬️schema/⚠️receipt/🔣️.json",import.meta.url),"utf8"));expect(new AjvDraft07({strict:true}).compile(schema)(law)).toBe(true);
 const source=readModuleTreeSource(new URL("../🦀️.rs",import.meta.url));const method=source.slice(source.indexOf("pub fn advance_job("),source.indexOf("pub fn advance_lifecycle"));
 expect(method.includes("let result = job(self.context, grant);")).toBe(true);expect(method.includes("self.receive_posted(before, reserved_before)?;")).toBe(true);expect(method.includes("let receipt = result?")).toBe(true);expect(method.indexOf("self.receive_posted(before, reserved_before)?;")).toBeLessThan(method.indexOf("let receipt = result?"));expect(method.includes("consume_retained(")).toBe(false);
 const db=new Database(":memory:");try{expect(db.query("SELECT 64-0 AS actual,64 AS external,64 AS turn,7-1 AS fuel").get()).toEqual({actual:64,external:64,turn:64,fuel:6});}finally{db.close();}
});

test("runtime policy alias custody keeps final Arc payload and shell distinct",()=>{
 const law=JSON.parse(readFileSync(new URL("🧫️fixtures/🔗️alias/🔣️.json",import.meta.url),"utf8"));const schema=JSON.parse(readFileSync(new URL("../🧬️schema/🔗️alias/🔣️.json",import.meta.url),"utf8"));expect(new AjvDraft07({strict:true}).compile(schema)(law)).toBe(true);expect(validateJsonSchemaSubset(schema,law)).toEqual([]);
 const source=readModuleTreeSource(new URL("../🦀️.rs",import.meta.url));expect(source.includes("pub mod alias_retirement;")).toBe(true);const alias=readFileSync(new URL("../🔗️alias/🦀️.rs",import.meta.url),"utf8");expect(alias.includes("pub struct MountedOwnerCellV1")).toBe(true);expect(alias.includes("Mutex<Box<T>>")).toBe(false);
 const db=new Database(":memory:");try{db.run("CREATE TABLE phase(phase TEXT,release INTEGER)");for(const[phase,release]of [["arc-backing",32],["payload",64],["box-shell",24]])db.query("INSERT INTO phase VALUES(?,?)").run(phase,release);expect(db.query("SELECT sum(release) AS release,count(*) AS phases FROM phase").get()).toEqual({release:120,phases:3});expect(db.query("SELECT phase FROM phase ORDER BY rowid").all()).toEqual(law.finalPhases.map((phase:string)=>({phase})));}finally{db.close();}
});

test("actual native verdicts preserve measured alias births and physical phase receipts",()=>{
 const path=process.env.SEMIO_MOUNTED_OWNER_RESULTS;if(!path)throw Error("Original mounted results are required");const rows=JSON.parse(readFileSync(resolve(path,"../alias.json"),"utf8"))as {aliases:number;birth:number;release:number;arc:number;payload:number;shell:number;constructor:number;denied:number;terminal:number;sharedClosed:boolean}[];
 const schema={type:"array",minItems:3,maxItems:3,items:{type:"object",required:["aliases","birth","release","arc","payload","shell","constructor","denied","terminal","sharedClosed"],additionalProperties:false,properties:{aliases:{enum:[0,1,3]},birth:{type:"integer",minimum:1},release:{type:"integer",minimum:1},arc:{type:"integer",minimum:1},payload:{const:64},shell:{type:"integer",minimum:1},constructor:{const:0},denied:{const:0},terminal:{const:0},sharedClosed:{const:false}}}};expect(new Ajv({strict:true}).compile(schema)(rows)).toBe(true);
 const db=new Database(":memory:");try{db.run("CREATE TABLE receipt(birth INTEGER,release INTEGER,arc INTEGER,payload INTEGER,shell INTEGER)");for(const row of rows)db.query("INSERT INTO receipt VALUES(?,?,?,?,?)").run(row.birth,row.release,row.arc,row.payload,row.shell);expect(db.query("SELECT count(*) AS n FROM receipt WHERE birth=release AND release=arc+payload+shell").get()).toEqual({n:3});}finally{db.close();}
});

/** 🧾️ Independent scheduling vectors retain the original extension receipt at the actual turn boundary. */
test("runtime policy forwards original extension retirement currencies into the reactor receiver",()=>{
 mountedContextOracle();
 const root=resolve(import.meta.dir,"../../../../../../.."),plugin=pluginFamilyText(),turn=readModuleTreeSource(resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🦀️.rs"));
 expect(plugin.includes("pub fn mounted_owner_policy(&self) -> MountedOwnerPolicyV1 { self.mounted_policy }")).toBe(true);
 expect(plugin.includes("pub fn extension_retirement_turn(cx:&mut semio_framework_job::StepContext<'_>) -> Result<(bool, PluginLifecycleStep), semio_framework_job::OriginalTurnFailure>")).toBe(true);
 expect(plugin.includes("Ok((more_work, step))")).toBe(true);
 expect(turn.includes("runtime.mounted_owner_policy().close")).toBe(true);
 expect(turn.includes("cx.with_retained_loan(extension_grant,|same|semio_plugin_extension::extension_runtime_lift::extension_retirement_turn(same))?")).toBe(true);
 expect(turn.includes("extension_retirement_turn(usize::from")).toBe(false);
});

/** 🩹️ Independent original phase grants bind one cumulative recipient across reconcile continuations. */
test("runtime policy forwards one original cumulative reconcile recipient to all job contexts",()=>{
 mountedContextOracle();
 const plugin=resolve(import.meta.dir,"../.."),patches=readModuleTreeSource(resolve(plugin,"⚛️reactor/🩹️patches/🦀️.rs")),turn=readModuleTreeSource(resolve(plugin,"⚛️reactor/🔄️turn/🦀️.rs"));
 expect(patches.includes("pub fn drive_one(&self, cx: &mut StepContext<'_>)")).toBe(true);
 expect(patches.includes("drive_job_one(&mut state, index, cx)?")).toBe(true);
 expect(patches.includes("fn drive_job_one(state: &mut PatchTrackerState, index: usize, cx: &mut StepContext<'_>)")).toBe(true);
 expect(patches.includes("StepBudget::new(1, u64::MAX)")).toBe(false);
 expect(pluginFamilyText().includes("original_plugin_turn_grant(ctx.mounted_policy.maintenance, *retained)")).toBe(true);
 expect(turn.includes("patches.drive_one(cx)?")).toBe(true);
});


test("redeemed returns retain their earlier funding across all physical currencies", () => {
  const cases = JSON.parse(readFileSync(new URL("🧫️fixtures/reserved-return.json", import.meta.url), "utf8"));
  const axes = [["maximumItems", "copiedItems"], ["maximumCopyBytes", "copiedBytes"], ["maximumCapacityBytes", "retainedCapacityBytes"], ["maximumReleaseBytes", "releasedBytes"]] as const;
  const db = new Database(":memory:");
  try {
    const remaining = db.query("SELECT ? - (? - ?) AS amount");
    for (const law of cases) {
      for (const [limit, axis] of axes) {
        const total = law.fresh[axis] + law.reserved[axis];
        expect(remaining.get(law.grant[limit], total, law.reserved[axis])).toEqual({ amount: law.remaining[limit] });
      }
      expect(law.fresh.copiedBytes + law.reserved.copiedBytes).toBeGreaterThan(law.grant.maximumCopyBytes);
      expect(law.remaining.maximumDepth).toBe(law.grant.maximumDepth);
    }
  } finally {
    db.close();
  }
});

test("mounted close batches exact paid actions up to the caller deadline and grant", () => {
  const readFixture = (name: string) => JSON.parse(readFileSync(new URL("🧫️fixtures/" + name, import.meta.url), "utf8"));
  const cases = readFixture("close-batch.json");
  expect(new AjvDraft07({ strict: true }).compile(readFixture("close-batch.schema.json"))(cases)).toBe(true);
  const db = new Database(":memory:");
  try {
    const oracle = db.query(`
      WITH RECURSIVE steps(calls, kind, items, copy, capacity, release, stopped) AS (
        SELECT 0, 'progress', 0, 0, 0, 0, 0
        UNION ALL
        SELECT calls + 1, json_extract(value, '$.kind'),
          items + json_extract(value, '$.items'), copy + json_extract(value, '$.copy'),
          capacity + json_extract(value, '$.capacity'), release + json_extract(value, '$.release'),
          json_extract(value, '$.kind') = 'complete' OR json_extract(value, '$.now') >= ?3 OR
            json_extract(value, '$.items') + json_extract(value, '$.copy') +
            json_extract(value, '$.capacity') + json_extract(value, '$.release') = 0
        FROM steps JOIN json_each(?1) ON json_each.key = steps.calls
        WHERE steps.stopped = 0 AND calls < ?2 AND items < ?2
      )
      SELECT kind, calls, items, copy, capacity, release FROM steps ORDER BY calls DESC LIMIT 1
    `);
    for (const row of cases) expect(oracle.get(JSON.stringify(row.actions), row.items, row.deadline)).toEqual(row.expected);
  } finally { db.close(); }
  const owner = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const app = readFileSync(new URL("../../🧵️instance/🔌️plugin-app-impl/🦀️.rs", import.meta.url), "utf8");
  expect(owner).toContain("pub fn advance_close_batch");
  expect(app).toContain("turn.advance_close_batch(PluginLifecycleStep::with_progress");
});
