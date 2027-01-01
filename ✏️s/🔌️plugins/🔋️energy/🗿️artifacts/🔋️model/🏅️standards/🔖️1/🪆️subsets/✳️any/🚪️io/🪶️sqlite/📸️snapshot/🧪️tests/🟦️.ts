import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import corpus from "./🧫️fixtures/🔣️.json";
import cellCorpus from "./🧫️fixtures/📏️cells/🔣️.json";

const ddl=readFileSync(new URL("../🗄️.sql",import.meta.url),"utf8");
test("Energy handcrafted SQL has exact relational IEEE and structural foreign-key domains",()=>{
 const db=new Database(":memory:");try{db.exec("PRAGMA foreign_keys=ON");db.exec(ddl);
 const tables=db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").all() as {name:string}[];
 expect(tables.length).toBe(79);
 for(const {name} of tables){const columns=db.query(`PRAGMA table_info(${name})`).all() as {name:string,type:string}[];const names=columns.map(column=>column.name);for(const column of columns.filter(column=>column.type==="REAL")){expect(names).toContain(`${column.name}_ieee754_bits`);expect(names).toContain(`${column.name}_ieee754_class`);}expect(names.some(name=>name==="json"||name==="payload")).toBe(false);}
 expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
 }finally{db.close();}
});
test("Energy independent SQLite retains duplicate unresolved domain IDs and raw numeric words",()=>{
 const db=new Database(":memory:",{safeIntegers:true});try{db.exec("PRAGMA foreign_keys=ON");db.exec(ddl);
 db.query("INSERT INTO energy_document VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)").run(1,corpus.schema,"oracle","1",0,0,0,0,0,0,0,0,255,255,65535,0n,"finite",0n,"finite",0n,"finite",0n,"finite",0n,"finite",0n,"finite");
 for(let ordinal=0;ordinal<corpus.entityIds.length;ordinal++){db.query("INSERT INTO energy_constant_schedule VALUES (?,?,?,?,?,?,?)").run(ordinal+1,1,ordinal,corpus.entityIds[ordinal]!,null,BigInt.asIntN(64,BigInt(`0x${corpus.binary64Words[4]}`)),"nan");}
 const statement=db.query("SELECT schedule_id,value,value_ieee754_bits,value_ieee754_class FROM energy_constant_schedule ORDER BY ordinal");const rows=statement.all() as {schedule_id:bigint,value:null,value_ieee754_bits:bigint,value_ieee754_class:string}[];
 expect(rows.map(row=>row.schedule_id)).toEqual(corpus.entityIds.map(BigInt));expect(rows.every(row=>row.value===null&&row.value_ieee754_class==="nan"&&row.value_ieee754_bits===0x7ff8000000000042n)).toBe(true);expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
 }finally{db.close();}
});

import {fixture} from "./🧫️corpus/🟦️.ts";
import { energyModelToSqliteDatabase, energyModelFromSqliteDatabase } from "../🟦️.ts";
import type {EnergyModelSnapshot,EnergyModelArtifact,EnergyModelDiff} from "../../../../../../../../🟦️.ts";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
import {binary64} from "@semio-tech/framework/value/ieee754";
import {writeFileSync,mkdtempSync,rmSync} from "node:fs";
import {join} from "node:path";
test("Central air designs round trip through independent physical SQLite",async()=>{
 const source=fixture(),f=binary64;
 source.model.air_system_designs=[{id:90,air_loop_id:70,availability_schedule_id:1,setpoint_manager_id:80,minimum_supply_temperature_c:f(13),maximum_supply_temperature_c:f(35),fan_pressure_pa:f(600),fan_efficiency:f(.6),heat_recovery_effectiveness:f(.7),heating:{source:"NaturalGas",efficiency:f(.9),capacity_w:f(20000)},cooling:{capacity_w:f(15000),cop:f(3.2),sensible_heat_ratio:f(.75)},economizer:{FixedDryBulb:{lockout_c:f(19)}},terminals:[{zone_id:1,supply_flow_m3_s:f(.2),reheat:{source:"Electricity",efficiency:f(1),capacity_w:f(1500)}},{zone_id:2,supply_flow_m3_s:f(.3),reheat:null}]},{id:91,air_loop_id:71,availability_schedule_id:2,setpoint_manager_id:81,minimum_supply_temperature_c:f(12),maximum_supply_temperature_c:f(40),fan_pressure_pa:f(0),fan_efficiency:f(1),heat_recovery_effectiveness:null,heating:null,cooling:null,economizer:"DifferentialEnthalpy",terminals:[]}];
 const database=await energyModelToSqliteDatabase(source),bytes=await exportSqliteDatabase(database),db=Database.deserialize(bytes,{safeIntegers:true});let changed:Uint8Array;
 try{db.exec("PRAGMA foreign_keys=ON");expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT COUNT(*) AS count FROM energy_air_system_terminal").get()).toEqual({count:2n});expect(db.query("SELECT kind FROM energy_air_system_economizer ORDER BY design_id").all()).toEqual([{kind:"FixedDryBulb"},{kind:"DifferentialEnthalpy"}]);db.query("UPDATE energy_air_system_design SET fan_pressure_pa=NULL,fan_pressure_pa_ieee754_bits=?,fan_pressure_pa_ieee754_class='nan' WHERE ordinal=0").run(0x7ff8000000000042n);changed=db.serialize()}finally{db.close()}
 const restored=await energyModelFromSqliteDatabase(await importSqliteDatabase(changed));expect(restored.model.air_system_designs[0]!.fan_pressure_pa).toEqual({bits:0x7ff8000000000042n});source.model.air_system_designs[0]!.fan_pressure_pa={bits:0x7ff8000000000042n};expect(restored.model.air_system_designs).toEqual(source.model.air_system_designs);
 const all=Database.deserialize(bytes,{safeIntegers:true}),tables=["energy_air_system_design","energy_air_system_heating","energy_air_system_cooling","energy_air_system_economizer","energy_air_system_terminal","energy_air_system_terminal_reheat"];let edited:Uint8Array,count=0;
 try{for(const table of tables){for(const column of all.query(`PRAGMA table_info(${table})`).all() as {name:string;type:string}[]){if(column.type!=="REAL")continue;count+=Number((all.query(`SELECT COUNT(*) AS n FROM ${table} WHERE ${column.name}_ieee754_bits IS NOT NULL`).get() as {n:bigint}).n);all.query(`UPDATE ${table} SET ${column.name}=NULL,${column.name}_ieee754_bits=?,${column.name}_ieee754_class='nan' WHERE ${column.name}_ieee754_bits IS NOT NULL`).run(0x7ff8000000000042n)}}expect(count).toBe(19);edited=all.serialize()}finally{all.close()}
 const allRestored=await energyModelFromSqliteDatabase(await importSqliteDatabase(edited)),check=Database.deserialize(await exportSqliteDatabase(await energyModelToSqliteDatabase(allRestored)),{safeIntegers:true});
 try{let seen=0;for(const table of tables)for(const column of check.query(`PRAGMA table_info(${table})`).all() as {name:string}[]){if(!column.name.endsWith("_ieee754_bits"))continue;for(const row of check.query(`SELECT ${column.name} AS bits FROM ${table} WHERE ${column.name} IS NOT NULL`).all() as {bits:bigint}[]){expect(row.bits).toBe(0x7ff8000000000042n);seen++}}expect(seen).toBe(count)}finally{check.close()}
});
test("Energy artifact and sparse diff consume the same exact typed persisted owner",async()=>{
 const snapshot=fixture();const artifact:EnergyModelArtifact={...snapshot,resultsJson:corpus.artifactPreview};const diff:EnergyModelDiff={model:{schedules:{time_series:{inserted:[{index:0,row:snapshot.model.schedules.time_series[0]!}]}}},referencedModel:{kind:"detached"},weatherLink:{kind:"attached",link:snapshot.weatherLink!}};
 const restored:EnergyModelSnapshot={schema:artifact.schema,model:artifact.model,structure:artifact.structure,zones:artifact.zones,referencedModel:artifact.referencedModel,weatherLink:artifact.weatherLink};
 const database=await energyModelToSqliteDatabase(restored);expect(await energyModelFromSqliteDatabase(database)).toEqual(snapshot);expect(database.tables.find(table=>table.name==="energy_document")!.rows[0]!.values).not.toContain(artifact.resultsJson);expect(diff.model!.schedules!.time_series!.inserted![0]!.row.values).toEqual(snapshot.model.schedules.time_series[0]!.values);expect(artifact.structure.target.artifactId).toBe(snapshot.structure.target.artifactId);expect([diff.referencedModel!.kind,diff.weatherLink!.kind].map(String)).toEqual(corpus.linkSlotDeltaKinds);
});
test("Energy complete typed source and physical SQLite roundtrip keeps every collection",async()=>{
 const source=fixture(),database=await energyModelToSqliteDatabase(source);expect(database.tables.filter(t=>t.rows.length>0).length).toBeGreaterThanOrEqual(65);expect(await energyModelFromSqliteDatabase(database)).toEqual(source);const bytes=await exportSqliteDatabase(database);expect(await energyModelFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(source);
 const root=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!root)throw Error("ticket output directory missing");const dir=mkdtempSync(join(root,"energy-oracle-")),file=join(dir,"model.sqlite");writeFileSync(file,bytes);const db=new Database(file);try{db.exec("PRAGMA foreign_keys=ON");expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT COUNT(*) AS count FROM energy_surface_vertex").get()).toEqual({count:source.model.surfaces.reduce((count,surface)=>count+surface.vertices_m.length,0)});expect(db.query("SELECT entity_id,name,surface_id,construction_id,area_m2,height_m,sill_height_m FROM energy_door ORDER BY ordinal").all()).toEqual(corpus.completeModel.doors.map(({id,name,surface_id,construction_id,area_m2,height_m,sill_height_m})=>({entity_id:id,name,surface_id,construction_id,area_m2,height_m,sill_height_m})));expect(db.query("SELECT x_m,y_m,z_m FROM energy_door_vertex ORDER BY ordinal").all()).toEqual(corpus.completeModel.doors[0]!.vertices_m.map(([x_m,y_m,z_m])=>({x_m,y_m,z_m})));db.query("UPDATE energy_zone SET name=? WHERE id=1").run("edited by independent SQLite");}finally{db.close()}
 try{const edited=await energyModelFromSqliteDatabase(await importSqliteDatabase(readFileSync(file)));expect(edited.model.zones[0]!.name).toBe("edited by independent SQLite");expect(edited.structure.childId).not.toBe(edited.structure.target.artifactId);}finally{rmSync(dir,{recursive:true,force:true})}
});
test("Energy full raw-word scalar states and optional presence are queryable",async()=>{
 const source=fixture();for(const hex of corpus.binary64Words){const value={bits:BigInt(`0x${hex}`)};source.model.site.latitude_deg=value;source.model.zones[0]!.volume_m3=value;source.model.ideal_loads[0]!.max_heating_capacity_w=value;source.model.schedules.daily[0]!.limits=null;const database=await energyModelToSqliteDatabase(source);const restored=await energyModelFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)));expect(restored.model.site.latitude_deg).toEqual(value);expect(restored.model.zones[0]!.volume_m3).toEqual(value);expect(restored.model.ideal_loads[0]!.max_heating_capacity_w).toEqual(value);expect(restored.model.schedules.daily[0]!.limits).toBeNull()}
},30_000);
test("Energy literal aliases and all link pin states preserve unsigned64 words",async()=>{
 for(const pin of [{kind:"head"}as const,{kind:"checkpoint",id:"\0!@/🌍"}as const,{kind:"snapshot",blob:{hash:"h\0🌍",size:0xffffffffffffffffn,mediaType:"m\0🌍"}}as const]){const s=fixture();s.referencedModel={target:{artifactId:"",dialect:{artifactKind:"s.energy.model",standard:"1",subset:"*"}},role:"role\0🌍",pin};s.weatherLink=s.referencedModel;expect(await energyModelFromSqliteDatabase(await energyModelToSqliteDatabase(s))).toEqual(s)}
});
test("Energy structural ownership, widths, scalar query consistency and schema constraints refuse",async()=>{
 const s=fixture(),d=await energyModelToSqliteDatabase(s);for(const patch of corpus.malformedRows){const table=patch.table,index=patch.column,value=patch.storage==="integer"?BigInt(patch.value):Number(patch.value);const bad=structuredClone(d),row=bad.tables.find(t=>t.name===table)!.rows[0]!;const values=[...row.values];values[index]=value;(row as {values:readonly(typeof values)[number][]}).values=values;await expect(energyModelFromSqliteDatabase(bad)).rejects.toThrow()}
 const duplicate=structuredClone(d),table=duplicate.tables.find(t=>t.name==="energy_zone")!,rows=[...table.rows,table.rows[0]!];(table as {rows:readonly(typeof rows)[number][]}).rows=rows;await expect(energyModelFromSqliteDatabase(duplicate)).rejects.toThrow();const weakened=structuredClone(d),zone=weakened.tables.find(t=>t.name==="energy_zone")!;(zone as {sql:string}).sql=zone.sql.replace("name TEXT NOT NULL","name TEXT");await expect(energyModelFromSqliteDatabase(weakened)).rejects.toThrow();
 const short=fixture();short.model.schedules.daily[0]!.hourly_values.pop();await expect(energyModelToSqliteDatabase(short)).rejects.toThrow();short.model.run_period.year=65536;await expect(energyModelToSqliteDatabase(short)).rejects.toThrow();
},30_000);
test("Energy source semantic copy and row frontiers cancel with finite caller budgets",async()=>{
 const s=fixture();s.model.name="🌍".repeat(corpus.controls.largeTextBytes);const d=await energyModelToSqliteDatabase(s),rows=d.tables.reduce((count,t)=>count+t.rows.length,0);for(const phase of["projectSnapshot","reconstructSnapshot"]as const){const controller=new AbortController();let reached=false;const options={signal:controller.signal,onProgress:(p:{phase:string;completed:number;total:number})=>{if(p.phase===phase&&p.total>corpus.controls.cancelAfter&&p.completed>=corpus.controls.cancelAfter&&p.completed<p.total){reached=true;controller.abort()}}};await expect(phase==="projectSnapshot"?energyModelToSqliteDatabase(s,options):energyModelFromSqliteDatabase(d,options)).rejects.toThrow();expect(reached).toBe(true)}
 for(const options of[{maxRows:rows-1},{maxValueBytes:16},{signal:AbortSignal.abort()}]){await expect(energyModelToSqliteDatabase(s,options)).rejects.toThrow();await expect(energyModelFromSqliteDatabase(d,options)).rejects.toThrow()}expect(await energyModelFromSqliteDatabase(await energyModelToSqliteDatabase(s,{maxRows:rows}),{maxRows:rows})).toEqual(s);
 const wide=fixture();wide.model.zones=Array.from({length:corpus.controls.wideRows},(_,n)=>({...wide.model.zones[0]!,name:`${n}`}));const controller=new AbortController();let interior=false;await expect(energyModelToSqliteDatabase(wide,{signal:controller.signal,onProgress:p=>{if(p.phase==="projectSnapshot"&&p.completed===corpus.controls.rowCheckpoint&&p.total===0){interior=true;controller.abort()}}})).rejects.toThrow();expect(interior).toBe(true);
});
test("Energy every populated IEEE field survives an independent SQLite edit",async()=>{
 const seed=await exportSqliteDatabase(await energyModelToSqliteDatabase(fixture()));for(const word of corpus.binary64Words){const bits=BigInt(`0x${word}`),buffer=new ArrayBuffer(8),view=new DataView(buffer);view.setBigUint64(0,bits);const value=view.getFloat64(0),kind=Number.isNaN(value)?"nan":value===Infinity?"positiveInfinity":value===-Infinity?"negativeInfinity":"finite",db=Database.deserialize(seed,{safeIntegers:true});let count=0;let bytes:Uint8Array;try{for(const table of db.query("SELECT name FROM sqlite_schema WHERE type='table'").all()as{name:string}[]){for(const c of db.query(`PRAGMA table_info(${table.name})`).all()as{name:string;type:string}[]){if(c.type!=="REAL")continue;count+=Number((db.query(`SELECT COUNT(*) AS count FROM ${table.name} WHERE ${c.name}_ieee754_bits IS NOT NULL`).get()as{count:bigint}).count);db.query(`UPDATE ${table.name} SET ${c.name}=?,${c.name}_ieee754_bits=?,${c.name}_ieee754_class=? WHERE ${c.name}_ieee754_bits IS NOT NULL`).run(Number.isNaN(value)?null:value,BigInt.asIntN(64,bits),kind)}}expect(count).toBe(188);bytes=db.serialize()}finally{db.close()}
 const snapshot=await energyModelFromSqliteDatabase(await importSqliteDatabase(bytes));const checked=Database.deserialize(await exportSqliteDatabase(await energyModelToSqliteDatabase(snapshot)),{safeIntegers:true});try{let actual=0;for(const table of checked.query("SELECT name FROM sqlite_schema WHERE type='table'").all()as{name:string}[]){for(const c of checked.query(`PRAGMA table_info(${table.name})`).all()as{name:string;type:string}[]){if(!c.name.endsWith("_ieee754_bits"))continue;for(const row of checked.query(`SELECT ${c.name} AS bits FROM ${table.name} WHERE ${c.name} IS NOT NULL`).all()as{bits:bigint}[]){expect(row.bits).toBe(BigInt.asIntN(64,bits));actual++}}}expect(actual).toBe(count);expect(checked.query("PRAGMA foreign_key_check").all()).toEqual([])}finally{checked.close()}}
},30_000);

/** 📏️ Counts every authored Energy cell with the independent physical SQLite engine. */
function energyPhysicalCensus(db:Database){
 expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
 const tables=(db.query("SELECT name FROM sqlite_schema WHERE type='table' ORDER BY name").all() as {name:string}[]).map(({name})=>{
  const columns=db.query("PRAGMA table_info("+name+")").all() as {name:string}[];
  const expression=columns.map(({name})=>{const column='"'+name.replaceAll('"','""')+'"';return "CASE typeof("+column+") WHEN 'integer' THEN 8 WHEN 'real' THEN 8 WHEN 'text' THEN length(CAST("+column+" AS BLOB)) WHEN 'blob' THEN length("+column+") WHEN 'null' THEN 0 ELSE NULL END"}).join("+");
  const extent=db.query("SELECT COUNT(*) AS rows,COALESCE(SUM("+expression+"),0) AS bytes FROM "+name).get() as {rows:bigint;bytes:bigint};
  return {table:name,rows:Number(extent.rows),semanticBytes:Number(extent.bytes)};
 });
 expect(tables.length).toBe(79);return{tables,rows:tables.reduce((n,t)=>n+t.rows,0),semanticBytes:tables.reduce((n,t)=>n+t.semanticBytes,0)};
}
test("Energy independent complete physical semantic census authority",async()=>{
 const seed=await exportSqliteDatabase(await energyModelToSqliteDatabase(fixture())),cases=[];
 {const db=Database.deserialize(seed,{safeIntegers:true});try{cases.push({case:"authored",...energyPhysicalCensus(db)})}finally{db.close()}}
 for(const word of corpus.binary64Words){
  const bits=BigInt("0x"+word),view=new DataView(new ArrayBuffer(8));view.setBigUint64(0,bits);const value=view.getFloat64(0),kind=Number.isNaN(value)?"nan":value===Infinity?"positiveInfinity":value===-Infinity?"negativeInfinity":"finite",db=Database.deserialize(seed,{safeIntegers:true});let bytes:Uint8Array;let expected;let changed=0;
  try{for(const {name} of db.query("SELECT name FROM sqlite_schema WHERE type='table'").all() as {name:string}[]){for(const column of db.query("PRAGMA table_info("+name+")").all() as {name:string;type:string}[]){if(column.type!=="REAL")continue;const c=column.name;changed+=Number((db.query("SELECT COUNT(*) AS count FROM "+name+" WHERE "+c+"_ieee754_bits IS NOT NULL").get() as {count:bigint}).count);db.query("UPDATE "+name+" SET "+c+"=?,"+c+"_ieee754_bits=?,"+c+"_ieee754_class=? WHERE "+c+"_ieee754_bits IS NOT NULL").run(Number.isNaN(value)?null:value,BigInt.asIntN(64,bits),kind)}}expect(changed).toBe(188);expected=energyPhysicalCensus(db);bytes=db.serialize()}finally{db.close()}
  const restored=await energyModelFromSqliteDatabase(await importSqliteDatabase(bytes)),check=Database.deserialize(await exportSqliteDatabase(await energyModelToSqliteDatabase(restored)),{safeIntegers:true});try{expect(energyPhysicalCensus(check)).toEqual(expected);cases.push({case:word,...expected})}finally{check.close()}
 }
 for(const pin of [{kind:"head"}as const,{kind:"checkpoint",id:"\0!@/🌍"}as const,{kind:"snapshot",blob:{hash:"h\0🌍",size:0xffffffffffffffffn,mediaType:"m\0🌍"}}as const]){
  const s=fixture();s.referencedModel={target:{artifactId:"",dialect:{artifactKind:"s.energy.model",standard:"1",subset:"*"}},role:"role\0🌍",pin};s.weatherLink=s.referencedModel;
  const db=Database.deserialize(await exportSqliteDatabase(await energyModelToSqliteDatabase(s)),{safeIntegers:true});try{cases.push({case:pin.kind,...energyPhysicalCensus(db)})}finally{db.close()}
 }
 expect(cases).toEqual(cellCorpus.cases);
},30_000);
