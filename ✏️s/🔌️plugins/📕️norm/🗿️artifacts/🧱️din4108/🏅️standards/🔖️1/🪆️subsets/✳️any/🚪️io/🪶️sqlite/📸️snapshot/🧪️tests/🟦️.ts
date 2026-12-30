import * as sqliteOwner from "../🟦️.ts";
import{expect,test}from"bun:test";
import Ajv from"ajv";
import fixture from"./🧫️fixtures/🔣️.json";
import pressureCases from "./🧫️fixtures/📏️pressure-cases.json";
import minimumCases from "./🧫️fixtures/🌡️minimum-cases.json";
import minimumScope from "./🧫️fixtures/🌡️minimum-scope.json";
import bondRouting from "./🧫️fixtures/🧷️bond-routing.json";
import bondCases from "./🧫️fixtures/🧷️bond-cases.json";
import moistureCases from "./🧫️fixtures/💧annex-a-cases.json";
import {parseDin4108Snapshot} from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import schema from"../../../../🧬️schema/📸️snapshot/🔣️.json";
import {Database} from "bun:sqlite";
import {Buffer} from "node:buffer";
import controls from "./🧫️fixtures/🎛️control.json";
import words from "./🧫️fixtures/🔢️binary64.json";
import choices from "./🧫️fixtures/🛂️choices.json";
import { DIN4108_SQLITE_SCHEMA, din4108SnapshotToSqliteDatabase, din4108SnapshotFromSqliteDatabase, type Din4108SqliteSnapshot } from "../🟦️.ts";
import {binary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
test("DIN4108 complete neutral snapshot agrees with independent JSON schema",()=>{expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true)});
test("DIN4108 owning facade exposes both semantic SQLite directions",()=>{expect(Object.hasOwn(sqliteOwner,"din4108SnapshotToSqliteDatabase")).toBe(true);expect(Object.hasOwn(sqliteOwner,"din4108SnapshotFromSqliteDatabase")).toBe(true)});
test("DIN4108 schema owns closed complete root and nested field shapes",()=>{const ajv=new Ajv({strict:false});expect(ajv.validate(schema,{...fixture,unknown:true})).toBe(false);expect(ajv.validate(schema,{...fixture,elements:[{...fixture.elements[0],layers:[{...fixture.elements[0].layers[0],segments:[{}]}]}]})).toBe(false);expect(ajv.validate(schema,{...fixture,zones:[{...fixture.zones[0],unknown:true}]})).toBe(false)});

function ownedFixture():Din4108SqliteSnapshot{
 const f=fixture;return{...f,climateZone:f.climateZone as Din4108SqliteSnapshot["climateZone"],tIntC:binary64(f.tIntC),rhInt:binary64(f.rhInt),airtightnessN50:binary64(f.airtightnessN50),zones:f.zones.map(z=>({...z,floorAreaM2:binary64(z.floorAreaM2),windows:z.windows.map(w=>({...w,inclinationDeg:binary64(w.inclinationDeg),areaM2:binary64(w.areaM2),gValue:binary64(w.gValue),shadingFc:binary64(w.shadingFc)}))})),elements:f.elements.map(e=>({...e,orientationDeg:binary64(e.orientationDeg),inclinationDeg:binary64(e.inclinationDeg),areaM2:binary64(e.areaM2),deltaUG:binary64(e.deltaUG),deltaUF:binary64(e.deltaUF),deltaUR:binary64(e.deltaUR),layers:e.layers.map(l=>({...l,thicknessM:binary64(l.thicknessM),lambda:binary64(l.lambda),mu:binary64(l.mu),density:binary64(l.density),segments:l.segments.map(s=>({...s,fraction:binary64(s.fraction),lambda:binary64(s.lambda),mu:binary64(s.mu),density:binary64(s.density)}))}))})),thermalBridges:f.thermalBridges.map(b=>({...b,psi:binary64(b.psi),lengthM:binary64(b.lengthM)}))};
}
function nativeWord(value:number):bigint{const b=Buffer.alloc(8);b.writeDoubleBE(value);return b.readBigUInt64BE()}
function setEveryWord(s:Din4108SqliteSnapshot,v:Binary64):void{
 s.tIntC=v;s.rhInt=v;s.airtightnessN50=v;for(const z of s.zones){z.floorAreaM2=v;for(const w of z.windows){w.inclinationDeg=v;w.areaM2=v;w.gValue=v;w.shadingFc=v}}
 for(const e of s.elements){e.orientationDeg=v;e.inclinationDeg=v;e.areaM2=v;e.deltaUG=v;e.deltaUF=v;e.deltaUR=v;for(const l of e.layers){l.thicknessM=v;l.lambda=v;l.mu=v;l.density=v;for(const segment of l.segments){segment.fraction=v;segment.lambda=v;segment.mu=v;segment.density=v}}}for(const b of s.thermalBridges){b.psi=v;b.lengthM=v}
}
test("DIN4108 independent SQLite queries every nested relationship and applies semantic edits",async()=>{
 expect(DIN4108_SQLITE_SCHEMA).toBe(await Bun.file(new URL("../🗄️.sql",import.meta.url)).text());const expected=ownedFixture(),database=await din4108SnapshotToSqliteDatabase(expected);expect(await din4108SnapshotFromSqliteDatabase(database)).toEqual(expected);
 const db=Database.deserialize(await exportSqliteDatabase(database));try{expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT e.ordinal AS element,l.ordinal AS layer,s.ordinal AS segment,s.fraction FROM din4108_segment s JOIN din4108_layer l ON l.id=s.layer_id JOIN din4108_element e ON e.id=l.element_id ORDER BY e.ordinal,l.ordinal,s.ordinal").all()).toEqual(fixture.elements.flatMap((e,element)=>e.layers.flatMap((l,layer)=>l.segments.map((s,segment)=>({element,layer,segment,fraction:s.fraction})))));expect(db.query("SELECT z.ordinal AS zone,w.ordinal AS window,w.area_m2 FROM din4108_window w JOIN din4108_zone z ON z.id=w.zone_id ORDER BY z.ordinal,w.ordinal").all()).toEqual(fixture.zones.flatMap((z,zone)=>z.windows.map((w,window)=>({zone,window,area_m2:w.areaM2}))));
  db.run("UPDATE din4108_segment SET fraction=0.625,fraction_ieee754_bits=?,fraction_ieee754_class='finite',material_logical_id='Geändert 世界' WHERE id=1",[BigInt.asIntN(64,nativeWord(0.625))]);db.run("UPDATE din4108_element SET zone_logical_id='unresolved zone' WHERE id=1");db.run("UPDATE din4108_document SET climate_zone='Zone1',has_mechanical_ventilation=0,bb2_details_conform=1");expected.elements[0]!.layers[0]!.segments[0]!.fraction={bits:nativeWord(0.625)};expected.elements[0]!.layers[0]!.segments[0]!.materialId="Geändert 世界";expected.elements[0]!.zoneId="unresolved zone";expected.climateZone="Zone1";expected.hasMechanicalVentilation=false;expected.bb2DetailsConform=true;expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
 }finally{db.close()}
});
for(const text of words.ieee754Binary64Bits)test(`DIN4108 every numeric field retains independent word ${text}`,async()=>{
 const expected=ownedFixture(),v={bits:BigInt(text)};setEveryWord(expected,v);const db=Database.deserialize(await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(expected)),{safeIntegers:true});try{const b=Buffer.alloc(8);b.writeBigUInt64BE(v.bits);const scalar=b.readDoubleBE();let checked=0;for(const name of ["document","zone","window","element","layer","segment","thermal_bridge"]){const table=`din4108_${name}`,columns=db.query(`PRAGMA table_info(${table})`).all() as {name:string}[];for(const column of columns.filter(c=>c.name.endsWith("_ieee754_bits"))){const field=column.name.slice(0,-13);for(const row of db.query(`SELECT ${field} AS value,${column.name} AS bits FROM ${table}`).all() as {value:number|null;bits:bigint}[]){expect(BigInt.asUintN(64,row.bits)).toBe(v.bits);expect(row.value).toBe(Number.isNaN(scalar)?null:scalar);checked++}}}expect(checked).toBeGreaterThanOrEqual(24);expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});
test("DIN4108 JSON schema preserves the three closed climate choices",()=>{const ajv=new Ajv({strict:false});for(const climateZone of choices.climateZone)expect(ajv.validate(schema,{...fixture,climateZone})).toBe(true);for(const climateZone of choices.refusedClimateZone)expect(ajv.validate(schema,{...fixture,climateZone})).toBe(false)});
for(const climateZone of choices.refusedClimateZone)test(`DIN4108 refuses a stored climate zone ${climateZone} and names its field`,async()=>{expect(()=>parseDin4108Snapshot({...fixture,climateZone})).toThrow("climateZone");await expect(din4108SnapshotToSqliteDatabase({...ownedFixture(),climateZone} as unknown as Din4108SqliteSnapshot)).rejects.toThrow("climateZone");const db=Database.deserialize(await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(ownedFixture())));try{expect(()=>db.run("UPDATE din4108_document SET climate_zone=?",[climateZone])).toThrow("CHECK constraint failed");db.run("PRAGMA ignore_check_constraints=ON");db.run("UPDATE din4108_document SET climate_zone=?",[climateZone]);const stored=await importSqliteDatabase(new Uint8Array(db.serialize()));await expect(din4108SnapshotFromSqliteDatabase(stored)).rejects.toThrow("climateZone")}finally{db.close()}});
for(const climateZone of choices.climateZone)test(`DIN4108 retains climate choice ${climateZone}`,async()=>{const expected={...ownedFixture(),climateZone} as Din4108SqliteSnapshot;expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(expected))))).toEqual(expected)});
test("DIN4108 empty collections retain ten independent domain tables",async()=>{const expected={...ownedFixture(),zones:[],elements:[],thermalBridges:[]},database=await din4108SnapshotToSqliteDatabase(expected);expect(database.tables.length).toBe(10);expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)))).toEqual(expected)});
test("DIN4108 rejects malformed closed choices booleans structural parents ordinals and exact word companions",async()=>{
 const database=await din4108SnapshotToSqliteDatabase(ownedFixture());for(const sql of ["UPDATE din4108_document SET climate_zone='unknown'","UPDATE din4108_document SET has_mechanical_ventilation=2","UPDATE din4108_document SET bb2_details_conform=-1","UPDATE din4108_zone SET document_id=99 WHERE id=1","UPDATE din4108_window SET zone_id=99 WHERE id=1","UPDATE din4108_element SET document_id=99 WHERE id=1","UPDATE din4108_layer SET element_id=99 WHERE id=1","UPDATE din4108_segment SET layer_id=99 WHERE id=1","UPDATE din4108_thermal_bridge SET document_id=99 WHERE id=1","UPDATE din4108_zone SET ordinal=0 WHERE id=2","UPDATE din4108_window SET ordinal=0 WHERE id=2","UPDATE din4108_layer SET ordinal=0 WHERE id=2","UPDATE din4108_segment SET ordinal=0 WHERE id=2","UPDATE din4108_element SET ordinal=99 WHERE id=1","UPDATE din4108_document SET t_int_c_ieee754_class='nan'","DELETE FROM din4108_document"]){const db=Database.deserialize(await exportSqliteDatabase(database));try{db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}
 await expect(din4108SnapshotToSqliteDatabase(ownedFixture(),{maxRows:1})).rejects.toThrow();await expect(din4108SnapshotFromSqliteDatabase(database,{maxValueBytes:0})).rejects.toThrow();
});
/** 🚦️ An independent SQLite engine refuses an unknown word exactly where the schema closes the choice, and keeps the open words. */
test("DIN4108 every closed choice column is closed in the database itself",async()=>{
 const closed=[schema.properties,...Object.values(schema.$defs).map(entry=>"properties" in entry?entry.properties:{})].flatMap(properties=>Object.entries(properties)).filter(([,field])=>"enum" in field||"$ref" in field&&"enum" in schema.$defs[(field.$ref as string).slice("#/$defs/".length) as keyof typeof schema.$defs]).map(([name])=>name.replace(/[A-Z]/g,letter=>"_"+letter.toLowerCase()));
 expect(choices.choiceColumns.map(([,column])=>column)).toEqual(closed);
 const db=Database.deserialize(await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(ownedFixture())));
 try{
  for(const[table,column]of choices.choiceColumns)expect(()=>db.run(`UPDATE ${table} SET ${column}='unknown'`),`${table}.${column}`).toThrow("CHECK constraint failed");
  for(const[table,column]of choices.booleanColumns)expect(()=>db.run(`UPDATE ${table} SET ${column}=2`),`${table}.${column}`).toThrow("CHECK constraint failed");
  for(const[table,column]of choices.openWordColumns){db.run(`UPDATE ${table} SET ${column}='unknown'`);expect(db.query(`SELECT DISTINCT ${column} AS word FROM ${table}`).all(),`${table}.${column}`).toEqual([{word:"unknown"}])}
  await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())));
 }finally{db.close()}
});
test("DIN4108 initial and nested expensive operations support cancellation and bounded large text",async()=>{
 const expected=ownedFixture(),initial=new AbortController();initial.abort();await expect(din4108SnapshotToSqliteDatabase(expected,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");const database=await din4108SnapshotToSqliteDatabase(expected);await expect(din4108SnapshotFromSqliteDatabase(database,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");expected.elements[0]!.layers[0]!.segments=Array.from({length:controls.entityCount},()=>({...expected.elements[0]!.layers[0]!.segments[0]!}));const large=await din4108SnapshotToSqliteDatabase(expected);
 for(const phase of ["projectSnapshot","reconstructSnapshot"] as const){const c=new AbortController();let reached=false;const options={signal:c.signal,onProgress:(event:{phase:string;completed:number})=>{if(event.phase===phase&&event.completed>=controls.cancelAt){reached=true;c.abort()}}};await expect(phase==="projectSnapshot"?din4108SnapshotToSqliteDatabase(expected,options):din4108SnapshotFromSqliteDatabase(large,options)).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true)}
 expected.usage="x".repeat(controls.largeTextBytes);await expect(din4108SnapshotToSqliteDatabase(expected,{maxValueBytes:controls.largeTextBytes-1})).rejects.toThrow();const c=new AbortController();let reached=false;await expect(din4108SnapshotToSqliteDatabase(expected,{signal:c.signal,onProgress:event=>{if(event.phase==="projectSnapshot"&&event.completed>0&&event.total===0){reached=true;c.abort()}}})).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true);
});

import NormSemanticAjv from "ajv/dist/2020.js";
import normSemanticContract from "./🧫️fixtures/🎛️semantic.json";

import {din4108SnapshotToSqliteDatabase as normSemanticProject,din4108SnapshotFromSqliteDatabase as normSemanticRestore} from "../🟦️.ts";
import {exportSqliteDatabase as normSemanticExport,importSqliteDatabase as normSemanticImport} from "@semio-tech/framework/io/sqlite-snapshot";
import {independentSqliteExtent as normIndependentExtent} from "@semio-tech/framework/io/sqlite-snapshot/testing/semantic-extent";
test("DIN4108 complete independent cells preserve copied limits and required empty metadata",async()=>{
 expect(normSemanticContract["schemaBytes"]).toEqual(7327);expect(normSemanticContract["tableWidths"]).toEqual({"din4108_case":7,"din4108_case_number":7,"din4108_case_text":5,"din4108_document":14,"din4108_element":25,"din4108_layer":22,"din4108_segment":17,"din4108_thermal_bridge":11,"din4108_window":17,"din4108_zone":9});expect(normSemanticContract["cases"]).toEqual([{"id":"full","rows":13,"valueBytes":1764},{"id":"emptyCollections","rows":1,"valueBytes":126}]);
 for(const item of normSemanticContract.cases){const source=ownedFixture();if(item.id==="emptyCollections"){source.zones=[];source.elements=[];source.thermalBridges=[];}const database=await normSemanticProject(source),bytes=await normSemanticExport(database);expect(normIndependentExtent(bytes)).toEqual({rows:item.rows,valueBytes:item.valueBytes,schemaBytes:normSemanticContract.schemaBytes,tableWidths:normSemanticContract.tableWidths});const limits={maxRows:item.rows,maxValueBytes:item.valueBytes,maxSchemaBytes:normSemanticContract.schemaBytes,maxTables:10,maxColumns:25};expect(await normSemanticProject(source,limits)).toEqual(database);expect(await normSemanticRestore(await normSemanticImport(bytes),limits)).toEqual(source);
  for(const short of[{...limits,maxRows:item.rows-1},{...limits,maxValueBytes:item.valueBytes-1},{...limits,maxSchemaBytes:limits.maxSchemaBytes-1},{...limits,maxTables:9},{...limits,maxColumns:24}]){await expect(normSemanticProject(source,short)).rejects.toThrow();await expect(normSemanticRestore(database,short)).rejects.toThrow();}
 }
});

test("DIN4108 pressure cases survive the TypeScript snapshot and independent SQLite reader", async () => {
 const source = {...fixture, cases: pressureCases};
 expect(new Ajv({strict:false}).validate(schema,source)).toBe(true);
 expect(parseDin4108Snapshot(source)).toEqual(source);
 const expected:Din4108SqliteSnapshot={...ownedFixture(),cases:pressureCases.map(row=>({...row,numbers:row.numbers.map(number=>({...number,value:binary64(number.value)}))}))};
 const bytes=await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(expected));
 const independent=Database.deserialize(bytes,{safeIntegers:true});
 try {
  const rows=independent.query("SELECT c.logical_id AS id, n.value FROM din4108_case c JOIN din4108_case_number n ON c.id=n.case_id WHERE n.logical_id='test_depressurisation' ORDER BY c.ordinal").all();
  expect(rows).toEqual([{id:"whole-volume-test",value:440},{id:"zone-pressure-test",value:2020}]);
 } finally {independent.close()}
 expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
});

test("DIN4108 preserves period inputs and prescriptive construction cases in the archive", async () => {
  const neutral = {...fixture, cases: moistureCases};
  expect(new Ajv({strict:false}).validate(schema, neutral)).toBe(true);
  expect(parseDin4108Snapshot(neutral)).toEqual(neutral);
  const expected:Din4108SqliteSnapshot={...ownedFixture(),cases:moistureCases.map(row=>({...row,numbers:row.numbers.map(number=>({...number,value:binary64(number.value)}))}))};
  const database=await din4108SnapshotToSqliteDatabase(expected);
  const bytes=await exportSqliteDatabase(database);
  const copied=await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes));
  expect(copied.cases).toEqual(expected.cases);
  const open=Database.deserialize(bytes);
  try {
   expect(open.query("SELECT n.value FROM din4108_case_number n JOIN din4108_case c ON n.case_id=c.id WHERE c.entry_id='DINA-01' AND n.logical_id='site_elevation'").get()).toEqual({value:700});
  } finally {open.close()}
});

test("DIN4108 bonded assembly laboratory evidence survives independent SQLite",async()=>{
 const neutral={...fixture,cases:bondCases};expect(new Ajv({strict:false}).validate(schema,neutral)).toBe(true);
 const expected:Din4108SqliteSnapshot={...ownedFixture(),cases:bondCases};
 const bytes=await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(expected));
 expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din4108_case_text WHERE logical_id='bond_report'").get()).toEqual({value:"report R1"})}finally{db.close()}
});

test("DIN4108 bond scope scenarios agree with independent SQLite",()=>{
 const db=new Database(":memory:");try{const classify=db.query("SELECT CASE WHEN ?1='other' OR ?2='no' OR ?3='yes' OR ?4='yes' THEN 'outside' WHEN ?1 IN ('tape','paste') AND ?2='yes' AND ?3='no' AND ?4='no' THEN 'inside' ELSE 'unknown' END AS scope");for(const row of bondRouting){expect(classify.get(row.kind,row.layer,row.uv,row.weather)).toEqual({scope:row.scope});expect(row.expected).toBe("UnverifiedBasis")}}finally{db.close()}
});

test("DIN4108 room applicability agrees with independent SQLite at both boundaries",()=>{
 const db=new Database(":memory:");try{const classify=db.query(`SELECT CASE WHEN trim(?1)='' THEN 'UnverifiedBasis' WHEN ?7='8' THEN CASE ?6 WHEN 'yes' THEN 'Info' WHEN 'no' THEN 'NotApplicable' ELSE 'UnverifiedBasis' END WHEN ?2='unheated' THEN 'NotApplicable' WHEN ?2='direct' AND ?4 IS NOT NULL THEN CASE WHEN ?4>=CASE ?7 WHEN '5' THEN 12 ELSE 19 END THEN 'Info' ELSE 'NotApplicable' END WHEN ?2='connected' AND trim(?3)<>'' AND ?5 IS NOT NULL THEN CASE WHEN ?5>=CASE ?7 WHEN '5' THEN 12 ELSE 19 END THEN 'Info' ELSE 'NotApplicable' END ELSE 'UnverifiedBasis' END AS status`);for(const row of minimumScope)expect(classify.get(row.room,row.mode,row.heatedRoom,row.direct,row.connected,row.occupied,row.section)).toEqual({status:row.expected})}finally{db.close()}
});

test("DIN4108 room connection and setpoint evidence survive independent SQLite",async()=>{
 const neutral={...fixture,cases:minimumCases};expect(new Ajv({strict:false}).validate(schema,neutral)).toBe(true);
 const expected:Din4108SqliteSnapshot={...ownedFixture(),cases:minimumCases.map(row=>({...row,numbers:row.numbers.map(number=>({...number,value:binary64(number.value)}))}))};
 const bytes=await exportSqliteDatabase(await din4108SnapshotToSqliteDatabase(expected));expect(await din4108SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din4108_case_number WHERE logical_id='room_connected_setpoint'").get()).toEqual({value:19})}finally{db.close()}
});
