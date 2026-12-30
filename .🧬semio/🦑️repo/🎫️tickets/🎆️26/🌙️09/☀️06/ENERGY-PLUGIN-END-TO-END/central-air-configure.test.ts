import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {produce} from "immer";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const root="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const model=JSON.parse(readFileSync(`${root}/🧬️schema/📸️snapshot/⚡️model/🔣️.json`,"utf8"));
const command=JSON.parse(readFileSync(`${root}/🧬️schema/🧬️mutations/🌬️air-system-design/🛠️configure/🧬️schema/🔣️.json`,"utf8"));
const designs=JSON.parse(readFileSync(`${root}/🧬️schema/📸️snapshot/🧳️state/🧪️tests/🌬️air-design.json`,"utf8")).designs;
test("the schema index resolves the editable central-air payload",async()=>{
 const shard=JSON.parse(readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index/✏️s/🔌️plugins/🔋️energy.json","utf8"));
 const modelPath=shard.documents[model.$id];
 expect(modelPath).toBe(`${root}/🧬️schema/📸️snapshot/⚡️model/🔣️.json`);
 const {mutationInputAudit}=await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🛂️manifest/📥️mutation-input-schema/🟦️.ts")).href);
 const audit=mutationInputAudit(command,(id:string)=>id===model.$id?model:undefined);
 expect(audit.findings).toEqual([]);
 expect(audit.inputs).toHaveLength(3);
});
test("the configure intent describes whole-design replacement and exact prior rank",()=>{
 const valid=new Ajv({strict:false}).addSchema(model).compile(command),db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE designs (rank INTEGER PRIMARY KEY, loop_id INTEGER NOT NULL UNIQUE, id INTEGER NOT NULL UNIQUE, data TEXT NOT NULL)");
  designs.forEach((v:any,i:number)=>db.query("INSERT INTO designs VALUES (?,?,?,?)").run(i,v.air_loop_id,v.id,JSON.stringify(v)));
  for(const [loop,design,index] of [[70,null,null],[70,produce(designs[0],(v:any)=>{v.fan_pressure_pa=800;}),null],[72,{...designs[1],id:92,air_loop_id:72},1]] as const){
   const intent={mutation:"configureAirSystem",airLoopId:loop,design,index};expect(valid(intent)).toBe(true);
   const before=db.query("SELECT rank,loop_id,id,data FROM designs ORDER BY rank").all() as {rank:number;loop_id:number;id:number;data:string}[];
   const previous=before.find(row=>row.loop_id===loop);const desired=before.filter(row=>row.loop_id!==loop).map(row=>JSON.parse(row.data));
   if(design!==null)desired.splice(previous?.rank??index??desired.length,0,design);
   const inverse={mutation:"configureAirSystem",airLoopId:loop,design:previous?JSON.parse(previous.data):null,index:previous?.rank??null};expect(valid(inverse)).toBe(true);
   const forward=produce(before.map(row=>JSON.parse(row.data)),(draft:any[])=>{const at=draft.findIndex(v=>v.air_loop_id===loop);if(at>=0)draft.splice(at,1);if(design!==null)draft.splice(at>=0?at:index??draft.length,0,design)});expect(forward).toEqual(desired);
   const restored=produce(forward,(draft:any[])=>{const at=draft.findIndex(v=>v.air_loop_id===loop);if(at>=0)draft.splice(at,1);if(inverse.design!==null)draft.splice(inverse.index??draft.length,0,inverse.design)});expect(restored).toEqual(before.map(row=>JSON.parse(row.data)));
  }
  expect(valid({mutation:"configureAirSystem",airLoopId:70,design:designs[0]})).toBe(false);
  const signed=produce(designs[0],(v:any)=>{v.fan_pressure_pa=-0});
  const bits=new DataView(new ArrayBuffer(8));bits.setFloat64(0,signed.fan_pressure_pa);expect(bits.getBigUint64(0)).toBe(0x8000000000000000n);
 }finally{db.close()}
});

test("the authored design's references and flow agree with independent SQL",()=>{
 const db=new Database(":memory:");try{
  db.exec("CREATE TABLE loops(id INTEGER PRIMARY KEY,flow REAL NOT NULL); CREATE TABLE schedules(id INTEGER PRIMARY KEY); CREATE TABLE managers(id INTEGER PRIMARY KEY); CREATE TABLE zones(id INTEGER PRIMARY KEY,multiplier INTEGER NOT NULL); CREATE TABLE served(loop_id INTEGER,zone_id INTEGER,PRIMARY KEY(loop_id,zone_id)); INSERT INTO loops VALUES(70,0.5),(71,0.1); INSERT INTO schedules VALUES(1),(2); INSERT INTO managers VALUES(80),(81); INSERT INTO zones VALUES(1,1),(2,1),(3,1); INSERT INTO served VALUES(70,1),(70,2),(71,3)");
  const check=(d:any)=>{const loop=db.query("SELECT flow FROM loops WHERE id=?").get(d.air_loop_id) as {flow:number}|null;if(!loop||!db.query("SELECT id FROM schedules WHERE id=?").get(d.availability_schedule_id)||!db.query("SELECT id FROM managers WHERE id=?").get(d.setpoint_manager_id))return false;const count=(db.query("SELECT COUNT(*) AS n FROM served WHERE loop_id=?").get(d.air_loop_id) as {n:number}).n;if(d.terminals.length!==count)return false;const seen=new Set<number>();let total=0;for(const t of d.terminals){const zone=db.query("SELECT multiplier FROM zones WHERE id=?").get(t.zone_id) as {multiplier:number}|null;if(!zone||!db.query("SELECT 1 FROM served WHERE loop_id=? AND zone_id=?").get(d.air_loop_id,t.zone_id)||seen.has(t.zone_id)||!(t.supply_flow_m3_s>0))return false;seen.add(t.zone_id);total+=t.supply_flow_m3_s*Math.max(1,zone.multiplier)}return Math.abs(total-loop.flow)<=1e-6*loop.flow};
  expect(check(designs[0])).toBe(true);expect(check(designs[1])).toBe(true);
  expect(check(produce(designs[0],(v:any)=>{v.availability_schedule_id=99}))).toBe(false);
  expect(check(produce(designs[0],(v:any)=>{v.terminals[0].supply_flow_m3_s=0.1}))).toBe(false);
  expect(check(produce(designs[0],(v:any)=>{v.terminals[0].zone_id=99}))).toBe(false);
  expect(check(produce(designs[0],(v:any)=>{v.terminals[1].zone_id=1}))).toBe(false);
  expect(check(produce(designs[0],(v:any)=>{v.terminals.pop();v.terminals[0].supply_flow_m3_s=0.5}))).toBe(false);
 }finally{db.close()}
});

test("row admission rejects both target-loop and original-ID ambiguity",()=>{
 const db=new Database(":memory:");try{
  db.exec("CREATE TABLE designs(rank INTEGER PRIMARY KEY,loop_id INTEGER NOT NULL,id INTEGER NOT NULL); INSERT INTO designs VALUES(0,70,90),(1,71,91)");
  const scan=(loop:number,id:number|null,index:number|null)=>{
   const matches=db.query("SELECT rank,id FROM designs WHERE loop_id=? ORDER BY rank").all(loop) as {rank:number;id:number}[];
   if(matches.length>1)return "duplicate-loop";
   if(id!==null&&db.query("SELECT 1 FROM designs WHERE loop_id<>? AND id=?").get(loop,id))return "duplicate-id";
   if(matches.length){if(db.query("SELECT 1 FROM designs WHERE rank<>? AND id=?").get(matches[0]!.rank,matches[0]!.id))return "duplicate-id";return `found:${matches[0]!.rank}:${matches[0]!.id}`}
   const count=(db.query("SELECT COUNT(*) AS n FROM designs").get() as {n:number}).n,rank=index??count;return rank>count?"invalid-rank":`insert:${rank}`;
  };
  expect(scan(70,90,null)).toBe("found:0:90");expect(scan(72,92,null)).toBe("insert:2");expect(scan(72,92,3)).toBe("invalid-rank");expect(scan(72,90,null)).toBe("duplicate-id");
  db.query("INSERT INTO designs VALUES(2,72,90)").run();expect(scan(70,null,null)).toBe("duplicate-id");db.query("INSERT INTO designs VALUES(3,70,93)").run();expect(scan(70,null,null)).toBe("duplicate-loop");
 }finally{db.close()}
});
