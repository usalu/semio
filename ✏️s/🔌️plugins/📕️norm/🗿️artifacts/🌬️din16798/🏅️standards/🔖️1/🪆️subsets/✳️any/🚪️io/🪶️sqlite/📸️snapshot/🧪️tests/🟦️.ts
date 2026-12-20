import * as sqliteOwner from "../🟦️.ts";
import{expect,test}from"bun:test";
import Ajv from"ajv";
import fixture from"./🧫️fixtures/🔣️.json";
import schema from"../../../../🧬️schema/📸️snapshot/🔣️.json";
import{Database}from"bun:sqlite";
import{Buffer}from"node:buffer";
import controls from"./🧫️fixtures/🎛️control.json";
import words from"./🧫️fixtures/🔢️binary64.json";
import choices from"./🧫️fixtures/🛂️choices.json";
import unoccupied from"./🧫️fixtures/🌙️unoccupied.json";
import local from"./🧫️fixtures/🌡️local.json";
import inspectionFixture from "./🧫️fixtures/🗂️inspection.json";
import hourly from"./🧫️fixtures/⏱️hourly.json";
import airflow from"./🧫️fixtures/envelope-wind.json";
import steady from"./🧫️fixtures/steady-pressure.json";
import { DIN16798_SQLITE_SCHEMA, din16798SnapshotToSqliteDatabase, din16798SnapshotFromSqliteDatabase, type Din16798SqliteSnapshot } from "../🟦️.ts";
import {binary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import{exportSqliteDatabase,importSqliteDatabase}from"@semio-tech/framework/io/sqlite-snapshot";
test("DIN16798 hourly evidence retains ordered binary64 samples in independent SQLite",async()=>{
 const {hours,sample:neutralSample,...evidence}=hourly;
 const validate=new Ajv({strict:false}).compile(schema),neutral={...fixture,zones:[{...fixture.zones[0],hourlyComfort:{...evidence,samples:Array.from({length:hours},()=>neutralSample)}},...fixture.zones.slice(1)]};
 expect(validate(neutral)).toBe(true);expect(validate({...neutral,zones:[{...neutral.zones[0],hourlyComfort:{...evidence,samples:[neutralSample]}}]})).toBe(false);
 const expected=ownedFixture(),sample={outdoorMeanC:binary64(hourly.sample.outdoorMeanC),operativeC:binary64(hourly.sample.operativeC),occupiedFraction:binary64(hourly.sample.occupiedFraction)};
 expected.zones[0]!.hourlyComfort={simulationValidation:hourly.simulationValidation,testReferenceYear:hourly.testReferenceYear,referencePoint:hourly.referencePoint,temperatureStratified:hourly.temperatureStratified,referenceHeightM:binary64(hourly.referenceHeightM),referenceHeightJustification:hourly.referenceHeightJustification,adjustableClothing:hourly.adjustableClothing,samples:Array.from({length:hourly.hours},()=>({...sample}))};
 expected.zones[0]!.hourlyComfort.samples[8759]!.operativeC={bits:0x8000000000000000n};
 expected.zones[0]!.hourlyComfort.samples[8759]!.outdoorMeanC={bits:0x7ff8000000000001n};
 expected.zones[0]!.hourlyComfort.samples[8759]!.occupiedFraction={bits:0x0000000000000001n};
 expected.zones[0]!.hourlyComfort.referenceHeightM={bits:0x8000000000000000n};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});try{
  expect(db.query("SELECT count(*) AS n,min(ordinal) AS first,max(ordinal) AS last FROM din16798_hourly_comfort_sample").get()).toEqual({n:8760n,first:0n,last:8759n});
  expect(db.query("SELECT operative_c_ieee754_bits AS bits FROM din16798_hourly_comfort_sample WHERE ordinal=8759").get()).toEqual({bits:-9223372036854775808n});
  expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.run("DELETE FROM din16798_hourly_comfort_sample WHERE ordinal=5");
  await expect(din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();
 }finally{db.close()}
 expected.zones[0]!.hourlyComfort.samples.pop();await expect(din16798SnapshotToSqliteDatabase(expected)).rejects.toThrow();
});
test("DIN16798 complete neutral snapshot agrees with independent JSON schema",()=>{expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true)});
test("DIN16798 archive preserves unoccupied ventilation evidence independently of occupied airflow",async()=>{
 const neutral={...fixture,zones:[{...fixture.zones[0],unoccupiedVentilation:unoccupied},...fixture.zones.slice(1)]};
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(neutral)).toBe(true);
 const expected=ownedFixture();
 expected.zones[0]={...expected.zones[0]!,unoccupiedVentilation:{
  operation:"nonResidentialPurge",assessedAreaM2:binary64(unoccupied.assessedAreaM2),
  zoneVolumeM3:binary64(unoccupied.zoneVolumeM3),minutesBeforeOccupancy:binary64(unoccupied.minutesBeforeOccupancy),
  residentialDesignRateLPerSM2:binary64(unoccupied.residentialDesignRateLPerSM2),outdoorAirM3H:binary64(unoccupied.outdoorAirM3H),
 }};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));
 expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 const independent=Database.deserialize(bytes);
 try{
  expect(independent.query("SELECT operation, outdoor_air_m3_h, minutes_before_occupancy FROM din16798_unoccupied_ventilation").all()).toEqual([
   {operation:"nonResidentialPurge",outdoor_air_m3_h:205,minutes_before_occupancy:90},
  ]);
 }finally{independent.close()}
});
test("DIN16798 owning facade exposes both semantic SQLite directions",()=>{expect(Object.hasOwn(sqliteOwner,"din16798SnapshotToSqliteDatabase")).toBe(true);expect(Object.hasOwn(sqliteOwner,"din16798SnapshotFromSqliteDatabase")).toBe(true)});
test("DIN16798 schema owns closed complete root and child shapes",()=>{const ajv=new Ajv({strict:false});expect(ajv.validate(schema,{...fixture,unknown:true})).toBe(false);expect(ajv.validate(schema,{...fixture,zones:[{}]})).toBe(false);expect(ajv.validate(schema,{...fixture,zones:[{...fixture.zones[0],unknown:true}]})).toBe(false);expect(ajv.validate(schema,{...fixture,ventSystems:[{...fixture.ventSystems[0],unknown:true}]})).toBe(false)});

test("DIN16798 wind and steady condition round trip through independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,siteWind:airflow.siteWind,steadyPressure:steady})).toBe(true);
 const w=airflow.siteWind,e=steady,p=steady.paths[0]!;const expected=ownedFixture();
 expected.siteWind={referenceWindSpeedMps:binary64(w.referenceWindSpeedMps),siteRoughnessFactor:binary64(w.siteRoughnessFactor),siteTopographyFactor:binary64(w.siteTopographyFactor),meteorologicalRoughnessFactor:binary64(w.meteorologicalRoughnessFactor),meteorologicalTopographyFactor:binary64(w.meteorologicalTopographyFactor),weatherReference:w.weatherReference,exposureReference:w.exposureReference};
 expected.steadyPressure={zoneId:e.zoneId,referenceTemperatureK:binary64(e.referenceTemperatureK),referenceDensityKgM3:binary64(e.referenceDensityKgM3),outsideTemperatureK:binary64(e.outsideTemperatureK),insideTemperatureK:binary64(e.insideTemperatureK),supplyKgH:binary64(e.supplyKgH),extractKgH:binary64(e.extractKgH),conditionReference:e.conditionReference,siteWindWeatherReference:e.siteWindWeatherReference,paths:[{id:p.id,kind:"envelopeLeakage",heightM:binary64(p.heightM),windPressureCoefficient:binary64(p.windPressureCoefficient),flowCoefficientM3HPaN:binary64(p.flowCoefficientM3HPaN),pressureExponent:binary64(p.pressureExponent),reference:p.reference}]};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT kind, logical_id FROM din16798_steady_pressure_path").get()).toEqual({kind:"envelopeLeakage",logical_id:"wall"});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});

test("DIN16798 pressure evidence round trips through independent SQLite",async()=>{
 const evidence={permeabilityM3HM2:2,referenceAreaM2:100,referencePressurePa:50,pressureExponent:0.677,testReference:"Test T-19"};
 const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,envelopePressureTest:evidence})).toBe(true);expect(validate({...fixture,envelopePressureTest:{...evidence,testReference:" "}})).toBe(false);
 const expected=ownedFixture();expected.envelopePressureTest={permeabilityM3HM2:binary64(2),referenceAreaM2:binary64(100),referencePressurePa:binary64(50),pressureExponent:binary64(0.677),testReference:evidence.testReference};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));const db=Database.deserialize(bytes);try{expect(db.query("SELECT permeability_m3_h_m2, reference_area_m2, test_reference FROM din16798_envelope_pressure_test").get()).toEqual({permeability_m3_h_m2:2,reference_area_m2:100,test_reference:"Test T-19"});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});

function ownedFixture():Din16798SqliteSnapshot{
 const f=fixture;return{envelopePressureTest:null,siteWind:null,steadyPressure:null,annex:f.annex as Din16798SqliteSnapshot["annex"],thetaRmC:binary64(f.thetaRmC),outdoorCo2Ppm:binary64(f.outdoorCo2Ppm),envelopeN50HInv:binary64(f.envelopeN50HInv),envelopeVolumeM3:binary64(f.envelopeVolumeM3),cellarAreaM2:binary64(f.cellarAreaM2),cellarVentilationM3H:binary64(f.cellarVentilationM3H),nightSetbackK:binary64(f.nightSetbackK),zones:f.zones.map(z=>({...z,unoccupiedVentilation:null,hourlyComfort:null,localThermalComfort:null,floorAreaM2:binary64(z.floorAreaM2),tOpWinterC:binary64(z.tOpWinterC),tOpSummerC:binary64(z.tOpSummerC),airSpeedMS:binary64(z.airSpeedMS),clothingClo:binary64(z.clothingClo),metabolicRateMet:binary64(z.metabolicRateMet),rhPercent:binary64(z.rhPercent),outdoorAirSuppliedM3H:binary64(z.outdoorAirSuppliedM3H),co2Ppm:binary64(z.co2Ppm),illuminanceLx:binary64(z.illuminanceLx),noiseDb:binary64(z.noiseDb),turbulenceIntensityPercent:binary64(z.turbulenceIntensityPercent)})),ventSystems:f.ventSystems.map(v=>({...v,inspectionEvidence:null,monthlyFanEvidence:null,sfpWM3S:binary64(v.sfpWM3S),heatRecoveryEta:binary64(v.heatRecoveryEta),humidificationRequiredKgH:binary64(v.humidificationRequiredKgH),humidificationProvidedKgH:binary64(v.humidificationProvidedKgH),fanQVM3S:binary64(v.fanQVM3S),fanTRunH:binary64(v.fanTRunH),ductTestPressurePa:binary64(v.ductTestPressurePa),ductLeakageM3SM2:binary64(v.ductLeakageM3SM2),designAirflowM3H:binary64(v.designAirflowM3H)}))};
}
function nativeWord(value:number):bigint{const b=Buffer.alloc(8);b.writeDoubleBE(value);return b.readBigUInt64BE()}
function setEveryWord(s:Din16798SqliteSnapshot,v:Binary64):void{
 s.thetaRmC=v;s.outdoorCo2Ppm=v;s.envelopeN50HInv=v;s.envelopeVolumeM3=v;s.cellarAreaM2=v;s.cellarVentilationM3H=v;s.nightSetbackK=v;
 for(const z of s.zones){z.floorAreaM2=v;z.tOpWinterC=v;z.tOpSummerC=v;z.airSpeedMS=v;z.clothingClo=v;z.metabolicRateMet=v;z.rhPercent=v;z.outdoorAirSuppliedM3H=v;z.co2Ppm=v;z.illuminanceLx=v;z.noiseDb=v;z.turbulenceIntensityPercent=v}
 for(const system of s.ventSystems){system.sfpWM3S=v;system.heatRecoveryEta=v;system.humidificationRequiredKgH=v;system.humidificationProvidedKgH=v;system.fanQVM3S=v;system.fanTRunH=v;system.ductTestPressurePa=v;system.ductLeakageM3SM2=v;system.designAirflowM3H=v}
}
test("DIN16798 schema matches closed annex and every native unsigned width",()=>{
 const ajv=new Ajv({strict:false});for(const value of choices.annex)expect(ajv.validate(schema,{...fixture,annex:value})).toBe(true);expect(ajv.validate(schema,{...fixture,annex:"unknown"})).toBe(false);
 for(const value of choices.invalidUnsigned32){expect(ajv.validate(schema,{...fixture,zones:[{...fixture.zones[0]!,occupants:value}]})).toBe(false);expect(ajv.validate(schema,{...fixture,ventSystems:[{...fixture.ventSystems[0]!,yearsSinceInspection:value}]})).toBe(false)}for(const value of choices.validUnsigned32){expect(ajv.validate(schema,{...fixture,zones:[{...fixture.zones[0]!,occupants:value}]})).toBe(true);expect(ajv.validate(schema,{...fixture,ventSystems:[{...fixture.ventSystems[0]!,yearsSinceInspection:value}]})).toBe(true)}
 for(const value of choices.invalidUnsigned8)expect(ajv.validate(schema,{...fixture,ventSystems:[{...fixture.ventSystems[0]!,sfpRequiredClass:value}]})).toBe(false);for(const value of choices.validUnsigned8)expect(ajv.validate(schema,{...fixture,ventSystems:[{...fixture.ventSystems[0]!,sfpRequiredClass:value}]})).toBe(true);
});
test("DIN16798 independent SQLite queries all ordered domain relationships and applies semantic edits",async()=>{
 expect(DIN16798_SQLITE_SCHEMA).toBe(await Bun.file(new URL("../🗄️.sql",import.meta.url)).text());const expected=ownedFixture(),database=await din16798SnapshotToSqliteDatabase(expected);expect(await din16798SnapshotFromSqliteDatabase(database)).toEqual(expected);
 const db=Database.deserialize(await exportSqliteDatabase(database));try{expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT z.ordinal,z.floor_area_m2,v.ordinal AS system_ordinal,v.sfp_w_m3_s FROM din16798_zone z JOIN din16798_vent_system v ON v.logical_id=z.vent_system_logical_id WHERE z.id=1 ORDER BY v.ordinal").all()).toEqual([{ordinal:0,floor_area_m2:120.25,system_ordinal:0,sfp_w_m3_s:1500.25},{ordinal:0,floor_area_m2:120.25,system_ordinal:1,sfp_w_m3_s:-1500.25}]);expect(db.query("SELECT vent_system_logical_id FROM din16798_zone WHERE id=2").get()).toEqual({vent_system_logical_id:"missing system"});
  db.run("UPDATE din16798_zone SET floor_area_m2=42.5,floor_area_m2_ieee754_bits=?,floor_area_m2_ieee754_class='finite',name='Geändert 世界',occupants=4294967294 WHERE id=1",[BigInt.asIntN(64,nativeWord(42.5))]);db.run("UPDATE din16798_vent_system SET sfp_required_class=254,years_since_inspection=4294967293 WHERE id=1");db.run("UPDATE din16798_document SET annex='En'");expected.zones[0]!.floorAreaM2={bits:nativeWord(42.5)};expected.zones[0]!.name="Geändert 世界";expected.zones[0]!.occupants=4294967294;expected.ventSystems[0]!.sfpRequiredClass=254;expected.ventSystems[0]!.yearsSinceInspection=4294967293;expected.annex="En";expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});
for(const text of words.ieee754Binary64Bits)test(`DIN16798 all twenty-eight numeric domains retain word ${text}`,async()=>{
 const expected=ownedFixture(),v={bits:BigInt(text)};setEveryWord(expected,v);const db=Database.deserialize(await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),{safeIntegers:true});try{const b=Buffer.alloc(8);b.writeBigUInt64BE(v.bits);const scalar=b.readDoubleBE(),r=db.query("SELECT theta_rm_c,theta_rm_c_ieee754_bits FROM din16798_document").get()as{theta_rm_c:number|null;theta_rm_c_ieee754_bits:bigint};expect(BigInt.asUintN(64,r.theta_rm_c_ieee754_bits)).toBe(v.bits);expect(r.theta_rm_c).toBe(Number.isNaN(scalar)?null:scalar);expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});
for(const annex of choices.annex)test(`DIN16798 retains owned annex ${annex}`,async()=>{const expected={...ownedFixture(),annex}as Din16798SqliteSnapshot;expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected))))).toEqual(expected)});
test("DIN16798 empty collections retain every independently queryable domain table",async()=>{const expected={...ownedFixture(),zones:[],ventSystems:[]},database=await din16798SnapshotToSqliteDatabase(expected);expect(database.tables.length).toBe(17);expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)))).toEqual(expected)});
test("DIN16798 rejects malformed choices unsigned widths ordinals document parents and words",async()=>{
 const database=await din16798SnapshotToSqliteDatabase(ownedFixture());for(const sql of["UPDATE din16798_document SET annex='unknown'","UPDATE din16798_zone SET occupants=4294967296 WHERE id=1","UPDATE din16798_vent_system SET sfp_required_class=256 WHERE id=1","UPDATE din16798_vent_system SET years_since_inspection=-1 WHERE id=1","UPDATE din16798_zone SET document_id=99 WHERE id=1","UPDATE din16798_zone SET ordinal=0 WHERE id=2","UPDATE din16798_zone SET ordinal=99 WHERE id=1","UPDATE din16798_vent_system SET document_id=99 WHERE id=1","UPDATE din16798_vent_system SET ordinal=0 WHERE id=2","UPDATE din16798_document SET theta_rm_c_ieee754_class='nan'","DELETE FROM din16798_document"]){const db=Database.deserialize(await exportSqliteDatabase(database));try{db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}
 await expect(din16798SnapshotToSqliteDatabase(ownedFixture(),{maxRows:1})).rejects.toThrow();await expect(din16798SnapshotFromSqliteDatabase(database,{maxValueBytes:0})).rejects.toThrow();
});
test("DIN16798 initial and nested expensive operations support cancellation and owned value admission",async()=>{
 const expected=ownedFixture(),initial=new AbortController();initial.abort();await expect(din16798SnapshotToSqliteDatabase(expected,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");const database=await din16798SnapshotToSqliteDatabase(expected);await expect(din16798SnapshotFromSqliteDatabase(database,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");expected.zones=Array.from({length:controls.entityCount},()=>({...expected.zones[0]!}));const large=await din16798SnapshotToSqliteDatabase(expected);
 for(const phase of["projectSnapshot","reconstructSnapshot"]as const){const c=new AbortController();let reached=false;const options={signal:c.signal,onProgress:(event:{phase:string;completed:number})=>{if(event.phase===phase&&event.completed>=controls.cancelAt){reached=true;c.abort()}}};await expect(phase==="projectSnapshot"?din16798SnapshotToSqliteDatabase(expected,options):din16798SnapshotFromSqliteDatabase(large,options)).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true)}
 expected.zones[0]!.name="x".repeat(controls.largeTextBytes);await expect(din16798SnapshotToSqliteDatabase(expected,{maxValueBytes:controls.largeTextBytes-1})).rejects.toThrow();const c=new AbortController();let reached=false;await expect(din16798SnapshotToSqliteDatabase(expected,{signal:c.signal,onProgress:event=>{if(event.phase==="projectSnapshot"&&event.completed>0&&event.total===0){reached=true;c.abort()}}})).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true);
});

import NormSemanticAjv from "ajv/dist/2020.js";
import normSemanticContract from "./🧫️fixtures/🎛️semantic.json";

import {din16798SnapshotToSqliteDatabase as normSemanticProject,din16798SnapshotFromSqliteDatabase as normSemanticRestore} from "../🟦️.ts";
import {exportSqliteDatabase as normSemanticExport,importSqliteDatabase as normSemanticImport} from "@semio-tech/framework/io/sqlite-snapshot";
import {independentSqliteExtent as normIndependentExtent} from "@semio-tech/framework/io/sqlite-snapshot/testing/semantic-extent";
test("DIN16798 complete independent cells preserve copied limits and required empty metadata",async()=>{
 expect(normSemanticContract["schemaBytes"]).toEqual(12995);expect(normSemanticContract["tableWidths"]).toEqual({"din16798_document":23,"din16798_envelope_pressure_test":14,"din16798_hourly_comfort":10,"din16798_hourly_comfort_sample":12,"din16798_inspection_airflow":6,"din16798_inspection_evidence":16,"din16798_inspection_optional_text":4,"din16798_local_thermal_comfort":2,"din16798_local_thermal_measurement":6,"din16798_monthly_fan_evidence":4,"din16798_monthly_fan_measurement":6,"din16798_site_wind":18,"din16798_steady_pressure":22,"din16798_steady_pressure_path":18,"din16798_unoccupied_ventilation":17,"din16798_vent_system":38,"din16798_zone":48});expect(normSemanticContract["cases"]).toEqual([{"id":"full","rows":5,"valueBytes":1499},{"id":"emptyCollections","rows":1,"valueBytes":164}]);
 for(const item of normSemanticContract.cases){const source=ownedFixture();if(item.id==="emptyCollections"){source.zones=[];source.ventSystems=[];}const database=await normSemanticProject(source),bytes=await normSemanticExport(database);expect(normIndependentExtent(bytes)).toEqual({rows:item.rows,valueBytes:item.valueBytes,schemaBytes:normSemanticContract.schemaBytes,tableWidths:normSemanticContract.tableWidths});const limits={maxRows:item.rows,maxValueBytes:item.valueBytes,maxSchemaBytes:normSemanticContract.schemaBytes,maxTables:17,maxColumns:48};expect(await normSemanticProject(source,limits)).toEqual(database);expect(await normSemanticRestore(await normSemanticImport(bytes),limits)).toEqual(source);
  for(const short of[{...limits,maxRows:item.rows-1},{...limits,maxValueBytes:item.valueBytes-1},{...limits,maxSchemaBytes:limits.maxSchemaBytes-1},{...limits,maxTables:16},{...limits,maxColumns:47}]){await expect(normSemanticProject(source,short)).rejects.toThrow();await expect(normSemanticRestore(database,short)).rejects.toThrow();}
 }
});

test("DIN16798 local thermal comfort retains null and exact measurement words in SQLite",async()=>{
 const neutral=local;
 const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,zones:[{...fixture.zones[0],localThermalComfort:neutral},...fixture.zones.slice(1)]})).toBe(true);
 expect(validate({...fixture,zones:[{...fixture.zones[0],localThermalComfort:{...neutral,warmCeilingAsymmetryK:-1}},...fixture.zones.slice(1)]})).toBe(false);
 const expected=ownedFixture();expected.zones[0]!.localThermalComfort={occupiedZoneBasis:neutral.occupiedZoneBasis,headAirTemperatureC:binary64(23),ankleAirTemperatureC:binary64(21),floorSurfaceTemperatureC:null,warmCeilingAsymmetryK:{bits:0x8000000000000000n},coolWallAsymmetryK:null,coolCeilingAsymmetryK:binary64(2),warmWallAsymmetryK:null};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));const db=Database.deserialize(bytes,{safeIntegers:true});try{
  expect(db.query("SELECT count(*) AS n FROM din16798_local_thermal_measurement").get()).toEqual({n:4n});
  expect(db.query("SELECT value_ieee754_bits AS bits FROM din16798_local_thermal_measurement WHERE kind='warmCeilingAsymmetryK'").get()).toEqual({bits:-9223372036854775808n});
  expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.run("INSERT INTO din16798_local_thermal_measurement (id,comfort_id,kind,value,value_ieee754_bits,value_ieee754_class) SELECT 999,comfort_id,kind,value,value_ieee754_bits,value_ieee754_class FROM din16798_local_thermal_measurement LIMIT 1");
  await expect(din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();
 }finally{db.close()}
});

const { originalDocuments, subsequentAlterations } = inspectionFixture;
if (originalDocuments !== "reviewed" || subsequentAlterations !== "noneAvailable") {
  throw Error("The inspection fixture must distinguish reviewed documents from absent records.");
}
const inspectionEvidence = {
  ...inspectionFixture,
  originalDocuments,
  subsequentAlterations,
} satisfies NonNullable<Din16798SqliteSnapshot["ventSystems"][number]["inspectionEvidence"]>;

test("DIN16798 documentary evidence survives independent SQLite and distinguishes absence from unknown",async()=>{
 const evidence=inspectionEvidence;
 const validate=new Ajv({strict:false}).compile(schema),neutral={...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]};
 expect(validate(neutral)).toBe(true);expect(validate({...neutral,ventSystems:[{...neutral.ventSystems[0],inspectionEvidence:{...evidence,originalDocuments:"missing"}}]})).toBe(false);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;
 const db=Database.deserialize(await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)));
 try{expect(db.query("SELECT original_documents,subsequent_alterations,subsequent_alterations_basis,visual_survey FROM din16798_inspection_evidence").get()).toEqual({original_documents:"reviewed",subsequent_alterations:"noneAvailable",subsequent_alterations_basis:"Archive search and owner interview",visual_survey:"Site survey 2026"});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);db.run("UPDATE din16798_inspection_evidence SET subsequent_alterations='unknown'");expected.ventSystems[0]!.inspectionEvidence!.subsequentAlterations="unknown";expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);expect(()=>db.run("UPDATE din16798_inspection_evidence SET original_documents='missing'")).toThrow()}finally{db.close()}
});

test("DIN16798 monthly and inspection evidence retain optional exact words and independent references",async()=>{
 const expected=ownedFixture(),system=expected.ventSystems[0]!;
 system.inspectionEvidence={...inspectionEvidence,supplyAirflowM3H:binary64(1200.25),extractAirflowM3H:{bits:0x8000000000000000n},fanPowerKw:binary64(1.25),fanPowerReference:"meter",filterFindings:"blocked"};
 system.monthlyFanEvidence={scope:"slovenianSimplified",reference:"audit",year:2024,m01Hours:binary64(100),m02Hours:null,m03Hours:binary64(0),m04Hours:null,m05Hours:null,m06Hours:null,m07Hours:null,m08Hours:null,m09Hours:null,m10Hours:null,m11Hours:null,m12Hours:null,supplyPowerKw:binary64(2),extractPowerKw:binary64(0),controlFactor:binary64(0.85)};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));const db=Database.deserialize(bytes,{safeIntegers:true});try{
  expect(db.query("SELECT kind,value_ieee754_bits AS bits FROM din16798_inspection_airflow WHERE kind='extract'").get()).toEqual({kind:"extract",bits:-9223372036854775808n});
  expect(db.query("SELECT count(*) AS n FROM din16798_monthly_fan_measurement").get()).toEqual({n:5n});
  expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.run("INSERT INTO din16798_monthly_fan_measurement SELECT 99,evidence_id,kind,value,value_ieee754_bits,value_ieee754_class FROM din16798_monthly_fan_measurement LIMIT 1");
  await expect(din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();db.run("DELETE FROM din16798_monthly_fan_measurement WHERE id=99");
  db.run("DELETE FROM din16798_inspection_airflow WHERE kind='extract'");const read=await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())));expect(read.ventSystems[0]!.inspectionEvidence!.extractAirflowM3H).toBeNull();expect(read.ventSystems[0]!.inspectionEvidence!.extractAirflowReference).toBe(inspectionFixture.extractAirflowReference);
 }finally{db.close()}
});

test("DIN16798 retains all twelve distinct monthly operating hours",async()=>{
 const expected=ownedFixture(),measurements=Object.fromEntries(Array.from({length:12},(_,i)=>[`m${String(i+1).padStart(2,"0")}Hours`,binary64(i*10)]));
 expected.ventSystems[0]!.monthlyFanEvidence={scope:"slovenianSimplified",reference:"full year",year:2024,supplyPowerKw:binary64(1.5),extractPowerKw:null,controlFactor:binary64(0.95),...measurements} as NonNullable<Din16798SqliteSnapshot["ventSystems"][number]["monthlyFanEvidence"]>;
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT count(*) AS n FROM din16798_monthly_fan_measurement").get()).toEqual({n:14});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});
