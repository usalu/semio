import { test,expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { readFile } from "node:fs/promises";
import fixture from "./draw-viewport-withdrawal-dec30.json" with {type:"json"};
const base="✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor";
const schema={type:"object",required:["sequence","viewport"],additionalProperties:false,properties:{sequence:{type:"integer",minimum:1,maximum:9007199254740991},viewport:{anyOf:[{type:"null"},{type:"object",required:["cssWidth","cssHeight","dpr"],additionalProperties:false,properties:{cssWidth:{type:"number",exclusiveMinimum:0},cssHeight:{type:"number",exclusiveMinimum:0},dpr:{type:"number",exclusiveMinimum:0}}}]}}};
test("the neutral wire and monotonic pane decisions have an independent oracle",()=>{
 const valid=new Ajv({strict:true}).compile(schema);for(const row of fixture.cases)expect(valid(row.value),row.name).toBe(row.valid);
 using db=new Database(":memory:");db.exec("create table pane (sequence integer not null, viewport text)");db.run("insert into pane values (0,null)");
 for(const row of fixture.steps){const updated=db.query("update pane set sequence=?,viewport=? where sequence<? returning sequence").get(row.sequence,JSON.stringify(row.viewport),row.sequence);expect(Boolean(updated)).toBe(row.published);}
 const last=db.query("select sequence,viewport from pane").get() as {sequence:number;viewport:string};expect(last.sequence).toBe(5);expect(JSON.parse(last.viewport)).toEqual(fixture.steps[5].viewport);
});
test("native source expresses required withdrawal, sequence fencing and measured-only sampling",async()=>{
 const command=await readFile(base+"/🎮️commands/📏️canvas-viewport/🦀️.rs","utf8");
 const transient=await readFile(base+"/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🫧️transient/🦀️.rs","utf8");
 const work=await readFile(base+"/🧾️bounded-commands/🦀️.rs","utf8");
 const sampler=await readFile(base+"/🖥️play-app/🦀️.rs","utf8");
 expect(command).toContain("#[value(required)]");expect(command).toContain("pub viewport: Option<DrawingCanvasViewportMeasurement>");expect(command).toContain("pub sequence: u64");
 expect(transient).toContain("pub viewport_sequence: u64");expect(work).toContain("payload.sequence <= transient.viewport_sequence");expect(work).toContain("transient.viewport_measurement = measurement");
 expect(work).toContain("ArtifactCommandWorkStep::Complete(Emit { ui_scope: semio_framework::kernel::UiDirtyScope::None, ..Default::default() })");
 expect(sampler).toContain("let measurement = state.viewport_measurement?");
});

test("raster fixture requires a measured pane before high-zoom demand",async()=>{
 const path=base+"/🖥️play-app/🔍️raster-quality/🧫️fixtures/🔣️.json";
 const data=JSON.parse(await readFile(path,"utf8"));
 const absent=data.cases.find((row:{name:string})=>row.name==="unmeasured high-zoom pane cannot request detail");
 expect(absent.dpr).toBeUndefined();expect(absent.expected).toBe(2048);
 const measured=data.cases.find((row:{name:string})=>row.name==="landscape zoom requests detail");
 expect(measured.dpr).toBe(1);expect(measured.expected).toBe(3072);
 using db=new Database(":memory:");
 const oracle=db.query("select max(zoom*dpr) as density from (select ? as zoom, null as dpr union all select ?, ?)").get(absent.zoom,measured.zoom,measured.dpr) as {density:number};
 expect(oracle.density).toBe(measured.zoom*measured.dpr);
});
