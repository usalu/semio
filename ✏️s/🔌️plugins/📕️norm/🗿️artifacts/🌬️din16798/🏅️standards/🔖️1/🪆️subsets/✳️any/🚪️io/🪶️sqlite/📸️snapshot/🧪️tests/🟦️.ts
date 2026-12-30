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
import {parseDin16798VentilationInspectionEvidence} from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import {parseDin16798Mutation} from "../../../../🧬️schema/🧬️mutations/🟦️.ts";
import method2Level1Fixture from "./🧫️fixtures/method2-level1.json";
import documentationReviewFixture from "./🧫️fixtures/📚️documentation-review.json";
import gasMitigationFixture from "./🧫️fixtures/🌫️gas-mitigation.json";
import filterMonitoringFixture from "./🧫️fixtures/🧭️filter-monitoring.json";
import airTerminalFixture from "./🧫️fixtures/🌬️air-terminals.json";
import filterMaintenanceFixture from "./🧫️fixtures/🧹️filter-maintenance.json";
import pressureFixture from "./🧫️fixtures/🌬️pressure.json";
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
 const f=fixture;return{envelopePressureTest:null,siteWind:null,steadyPressure:null,annex:f.annex as Din16798SqliteSnapshot["annex"],thetaRmC:binary64(f.thetaRmC),outdoorCo2Ppm:binary64(f.outdoorCo2Ppm),envelopeN50HInv:binary64(f.envelopeN50HInv),envelopeVolumeM3:binary64(f.envelopeVolumeM3),cellarAreaM2:binary64(f.cellarAreaM2),cellarVentilationM3H:binary64(f.cellarVentilationM3H),nightSetbackK:binary64(f.nightSetbackK),zones:f.zones.map(z=>({...z,unoccupiedVentilation:null,hourlyComfort:null,localThermalComfort:null,ventilationEffectiveness:null,ventilationEffectivenessReference:null,localAirTemperatureC:null,floorAreaM2:binary64(z.floorAreaM2),tOpWinterC:binary64(z.tOpWinterC),tOpSummerC:binary64(z.tOpSummerC),airSpeedMS:binary64(z.airSpeedMS),clothingClo:binary64(z.clothingClo),metabolicRateMet:binary64(z.metabolicRateMet),rhPercent:binary64(z.rhPercent),outdoorAirSuppliedM3H:binary64(z.outdoorAirSuppliedM3H),co2Ppm:binary64(z.co2Ppm),illuminanceLx:binary64(z.illuminanceLx),noiseDb:binary64(z.noiseDb),turbulenceIntensityPercent:binary64(z.turbulenceIntensityPercent)})),ventSystems:f.ventSystems.map(v=>({...v,inspectionEvidence:null,monthlyFanEvidence:null,sfpWM3S:binary64(v.sfpWM3S),heatRecoveryEta:binary64(v.heatRecoveryEta),humidificationRequiredKgH:binary64(v.humidificationRequiredKgH),humidificationProvidedKgH:binary64(v.humidificationProvidedKgH),fanQVM3S:binary64(v.fanQVM3S),fanTRunH:binary64(v.fanTRunH),ductTestPressurePa:binary64(v.ductTestPressurePa),ductLeakageM3SM2:binary64(v.ductLeakageM3SM2),designAirflowM3H:binary64(v.designAirflowM3H)}))};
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
test("DIN16798 empty collections retain every independently queryable domain table",async()=>{const expected={...ownedFixture(),zones:[],ventSystems:[]},database=await din16798SnapshotToSqliteDatabase(expected);expect(database.tables.length).toBe(20);expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)))).toEqual(expected)});
test("DIN16798 rejects malformed choices unsigned widths ordinals document parents and words",async()=>{
 const database=await din16798SnapshotToSqliteDatabase(ownedFixture());for(const sql of["UPDATE din16798_document SET annex='unknown'","UPDATE din16798_zone SET occupants=4294967296 WHERE id=1","UPDATE din16798_zone SET mechanical_cooling='some' WHERE id=1","UPDATE din16798_vent_system SET sfp_required_class=256 WHERE id=1","UPDATE din16798_vent_system SET years_since_inspection=-1 WHERE id=1","UPDATE din16798_zone SET document_id=99 WHERE id=1","UPDATE din16798_zone SET ordinal=0 WHERE id=2","UPDATE din16798_zone SET ordinal=99 WHERE id=1","UPDATE din16798_vent_system SET document_id=99 WHERE id=1","UPDATE din16798_vent_system SET ordinal=0 WHERE id=2","UPDATE din16798_document SET theta_rm_c_ieee754_class='nan'","DELETE FROM din16798_document"]){const db=Database.deserialize(await exportSqliteDatabase(database));try{db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}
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
 expect(normSemanticContract["schemaBytes"]).toEqual(23066);expect(normSemanticContract["tableWidths"]).toEqual({"din16798_document":23,"din16798_envelope_pressure_test":14,"din16798_hourly_comfort":10,"din16798_hourly_comfort_sample":12,"din16798_inspection_airflow":6,"din16798_inspection_evidence":17,"din16798_inspection_optional_text":4,"din16798_local_thermal_comfort":2,"din16798_local_thermal_measurement":6,"din16798_monthly_fan_evidence":4,"din16798_monthly_fan_measurement":6,"din16798_site_wind":18,"din16798_steady_pressure":22,"din16798_steady_pressure_path":18,"din16798_unoccupied_ventilation":17,"din16798_vent_system":38,"din16798_zone":49,"din16798_zone_effectiveness":4,"din16798_zone_effectiveness_reference":2,"din16798_zone_local_air_temperature":4});expect(normSemanticContract["cases"]).toEqual([{"id":"full","rows":5,"valueBytes":1512},{"id":"emptyCollections","rows":1,"valueBytes":164}]);
 for(const item of normSemanticContract.cases){const source=ownedFixture();if(item.id==="emptyCollections"){source.zones=[];source.ventSystems=[];}const database=await normSemanticProject(source),bytes=await normSemanticExport(database);expect(normIndependentExtent(bytes)).toEqual({rows:item.rows,valueBytes:item.valueBytes,schemaBytes:normSemanticContract.schemaBytes,tableWidths:normSemanticContract.tableWidths});const limits={maxRows:item.rows,maxValueBytes:item.valueBytes,maxSchemaBytes:normSemanticContract.schemaBytes,maxTables:20,maxColumns:49};expect(await normSemanticProject(source,limits)).toEqual(database);expect(await normSemanticRestore(await normSemanticImport(bytes),limits)).toEqual(source);
  for(const short of[{...limits,maxRows:item.rows-1},{...limits,maxValueBytes:item.valueBytes-1},{...limits,maxSchemaBytes:limits.maxSchemaBytes-1},{...limits,maxTables:19},{...limits,maxColumns:48}]){await expect(normSemanticProject(source,short)).rejects.toThrow();await expect(normSemanticRestore(database,short)).rejects.toThrow();}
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
 system.inspectionEvidence={...inspectionEvidence,supplyAirflowM3H:binary64(1200.25),extractAirflowM3H:{bits:0x8000000000000000n},fanPowerKw:binary64(1.25),fanPowerReference:"meter",filterFindings:"blocked",fanPerformanceTestReference:"common operating point"};
 system.monthlyFanEvidence={scope:"slovenianSimplified",reference:"audit",year:2024,m01Hours:binary64(100),m02Hours:null,m03Hours:binary64(0),m04Hours:null,m05Hours:null,m06Hours:null,m07Hours:null,m08Hours:null,m09Hours:null,m10Hours:null,m11Hours:null,m12Hours:null,supplyPowerKw:binary64(2),extractPowerKw:binary64(0),controlFactor:binary64(0.85)};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));const db=Database.deserialize(bytes,{safeIntegers:true});try{
  expect(db.query("SELECT kind,value_ieee754_bits AS bits FROM din16798_inspection_airflow WHERE kind='extract'").get()).toEqual({kind:"extract",bits:-9223372036854775808n});
  expect(db.query("SELECT count(*) AS n FROM din16798_monthly_fan_measurement").get()).toEqual({n:5n});
  expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='fanPerformanceTestReference'").get()).toEqual({value:"common operating point"});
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

test("DIN16798 effectiveness partial evidence survives independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const [factor,reference,air] of [[null,null,null],[0.8,null,null],[null,"design report",null],[null,null,23.5],[1.2,"measurement",0]] as const){
  const neutral={...fixture,zones:[{...fixture.zones[0],ventilationEffectiveness:factor,ventilationEffectivenessReference:reference,localAirTemperatureC:air},...fixture.zones.slice(1)]};
  expect(validate(neutral)).toBe(true);
  const expected=ownedFixture();expected.zones[0]!.ventilationEffectiveness=factor===null?null:binary64(factor);expected.zones[0]!.ventilationEffectivenessReference=reference;expected.zones[0]!.localAirTemperatureC=air===null?null:binary64(air);
  const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));
  const db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_zone_effectiveness").all()).toEqual(factor===null?[]:[{value:factor}]);expect(db.query("SELECT value FROM din16798_zone_effectiveness_reference").all()).toEqual(reference===null?[]:[{value:reference}]);expect(db.query("SELECT value FROM din16798_zone_local_air_temperature").all()).toEqual(air===null?[]:[{value:air}]);}finally{db.close()}
  expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 }
});

test("DIN16798 site sampling preserves absent, empty and zero values",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const [onSiteInspectedScope,onSiteMeasurementCount,onSiteSamplingReference] of [[null,null,null],["",0,""],["roof units",3,"site log"]] as const){
  const evidence={...inspectionFixture,onSiteInspectedScope,onSiteMeasurementCount,onSiteSamplingReference};
  expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence},...fixture.ventSystems.slice(1)]})).toBe(true);
  expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const mutation={ChangeVentInspectionEvidence:{ventId:"vent-central",newInspectionEvidence:evidence}};expect(parseDin16798Mutation(mutation)).toEqual(mutation);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence={...evidence,supplyAirflowM3H:null,extractAirflowM3H:null,fanPowerKw:null} as Din16798SqliteSnapshot["ventSystems"][number]["inspectionEvidence"];
  expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected))))).toEqual(expected);
 }
});


test("DIN16798 site sampling count accepts only optional unsigned 32-bit integers",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const count of [-1,0.5,4294967296])expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...inspectionFixture,onSiteMeasurementCount:count}},...fixture.ventSystems.slice(1)]})).toBe(false);
 for(const count of [null,0,4294967295])expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...inspectionFixture,onSiteMeasurementCount:count}},...fixture.ventSystems.slice(1)]})).toBe(true);
});

test("DIN16798 Method 1 signed pressure evidence keeps IEEE words and reference",async()=>{
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence={...inspectionEvidence,ahuPressureBeforePa:{bits:0x8000000000000000n},ahuPressureAfterPa:binary64(-60),filterPressureBeforePa:binary64(220),filterPressureAfterPa:binary64(15),method1PressureTestReference:"same test, operating point and gauge"};
 const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes,{safeIntegers:true});try{expect(db.query("SELECT value_ieee754_bits AS bits FROM din16798_inspection_airflow WHERE kind='ahuPressureBeforePa'").get()).toEqual({bits:-9223372036854775808n});expect(db.query("SELECT value_ieee754_bits AS bits FROM din16798_inspection_airflow WHERE kind='ahuPressureAfterPa'").get()).toEqual({bits:BigInt.asIntN(64,binary64(-60).bits)});expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='method1PressureTestReference'").get()).toEqual({value:"same test, operating point and gauge"});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 Method 1 neutral pressure contract accepts signed and nullable evidence",()=>{
 const validate=new Ajv({strict:false}).compile(schema), evidence={...inspectionFixture,...pressureFixture};
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence},...fixture.ventSystems.slice(1)]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const partial={...evidence,ahuPressureBeforePa:null,method1PressureTestReference:""};expect(parseDin16798VentilationInspectionEvidence(partial)).toEqual(partial);
});

test("DIN16798 heat exchanger inspection survives independent SQLite and distinguishes absence",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{heatExchangerState:"present",heatExchangerScope:"AHU 1",heatExchangerCondition:"intact",heatExchangerCleanliness:"dust deposits",heatExchangerReference:"survey"},{heatExchangerState:"absent",heatExchangerScope:"no exchanger",heatExchangerCondition:null,heatExchangerCleanliness:null,heatExchangerReference:"survey"},{heatExchangerState:"inaccessible",heatExchangerScope:"locked",heatExchangerCondition:null,heatExchangerCleanliness:null,heatExchangerReference:""}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='heatExchangerState'").get()).toEqual({value:fields.heatExchangerState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
 }
});

test("DIN16798 filter maintenance evidence survives independent SQLite",async()=>{
 const evidence={...inspectionFixture,...filterMaintenanceFixture};
 const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='filterRecordComparison'").get()).toEqual({value:filterMaintenanceFixture.filterRecordComparison});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 inlet and outlet inspection evidence survives independent SQLite",async()=>{
 const evidence={...inspectionFixture,...airTerminalFixture};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='airTerminalCleanliness'").get()).toEqual({value:airTerminalFixture.airTerminalCleanliness});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 inspection method roundtrips unknown, Method 1 and Method 2",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const inspectionMethod of [null,"method1","method2"] as const){const evidence={...inspectionFixture,inspectionMethod};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected));expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}
 expect(()=>parseDin16798VentilationInspectionEvidence({...inspectionFixture,inspectionMethod:"method3"})).toThrow();
});

test("DIN16798 filter monitoring evidence survives independent SQLite",async()=>{
 const evidence={...inspectionFixture,...filterMonitoringFixture};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='filterGaugeFindings'").get()).toEqual({value:filterMonitoringFixture.filterGaugeFindings});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 gas mitigation operating evidence survives independent SQLite",async()=>{
 const evidence={...inspectionFixture,...gasMitigationFixture};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='gasMitigationOperation'").get()).toEqual({value:"stopped"});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 documentation review survives independent SQLite",async()=>{
 const evidence={...inspectionFixture,...documentationReviewFixture};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='documentationAsBuiltComparison'").get()).toEqual({value:documentationReviewFixture.documentationAsBuiltComparison});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);}finally{db.close()}
});

test("DIN16798 ductwork observations survive independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{ductworkState:"present",ductworkScope:"supply duct",ductworkCondition:"sound",ductworkIntegrity:"sealed",ductworkCleanliness:"dust",ductworkReference:"survey"},{ductworkState:"inaccessible",ductworkScope:"concealed",ductworkCondition:null,ductworkIntegrity:null,ductworkCleanliness:"",ductworkReference:"survey"}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='ductworkState'").get()).toEqual({value:fields.ductworkState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}finally{db.close();}
 }
});

test("DIN16798 noise observations survive independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{noiseObservationState:"present",noiseObservationScope:"north fan",noiseProbableCause:"loose mount",noiseObservationReference:"survey"},{noiseObservationState:"inaccessible",noiseObservationScope:"roof fan",noiseProbableCause:"",noiseObservationReference:null}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='noiseObservationState'").get()).toEqual({value:fields.noiseObservationState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}finally{db.close();}
 }
});

test("DIN16798 access limitations survive independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{accessLimitationsState:"present",accessLimitationsScope:"roof fan",accessLimitationsReason:"locked hatch",accessLimitationsReference:"survey"},{accessLimitationsState:"absent",accessLimitationsScope:"plant room",accessLimitationsReason:"",accessLimitationsReference:null}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='accessLimitationsState'").get()).toEqual({value:fields.accessLimitationsState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}finally{db.close();}
 }
});

test("DIN16798 maintenance-based inspection scope survives independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{maintenanceScopeState:"present",maintenanceScopeAspects:"coil check",maintenanceScopeEvidence:"maintenance log",maintenanceScopeReference:"survey"},{maintenanceScopeState:"absent",maintenanceScopeAspects:"plant room",maintenanceScopeEvidence:"",maintenanceScopeReference:null}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='maintenanceScopeState'").get()).toEqual({value:fields.maintenanceScopeState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}finally{db.close();}
 }
});

test("DIN16798 terminal selection survives independent SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of [{terminalMeasurementState:"present",terminalMeasurementScope:"north supply",terminalSelectionGuidance:"representative branch",terminalSelectionReference:"survey"},{terminalMeasurementState:"absent",terminalMeasurementScope:"no airflow measurements",terminalSelectionGuidance:"",terminalSelectionReference:null}] as const){
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence;const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='terminalMeasurementState'").get()).toEqual({value:fields.terminalMeasurementState});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);}finally{db.close();}
 }
});

test("DIN16798 Method 2 level 1 evidence survives schema and SQLite",async()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const fields of method2Level1Fixture){const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='method2Level1Agreement'").get()).toEqual({value:fields.method2Level1Agreement});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...inspectionFixture,method2Level1Agreement:"assumed"}}]})).toBe(false);
 expect(()=>parseDin16798VentilationInspectionEvidence({...inspectionFixture,method2Level1Agreement:"assumed"})).toThrow();
 expect(()=>parseDin16798VentilationInspectionEvidence({...inspectionFixture,method2OnSiteVisit:"assumed"})).toThrow();
});

test("DIN16798 AHU inspection evidence survives independent schema and SQLite",async()=>{
 const fields={ahuObservationState:"present",ahuObservationScope:"Roof unit AHU-1",ahuObservationCondition:"Fan section intact",ahuCasingTightness:"Visible seal damaged",ahuCleanliness:"Clean",ahuObservationReference:"Site log A-1"};
 const evidence={...inspectionFixture,...fields};const validate=new Ajv({strict:false}).compile(schema);
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='ahuCasingTightness'").get()).toEqual({value:fields.ahuCasingTightness});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...evidence,ahuObservationState:"assumed"}}]})).toBe(false);
 expect(()=>parseDin16798VentilationInspectionEvidence({...evidence,ahuObservationState:"assumed"})).toThrow();
 const invalid=ownedFixture();invalid.ventSystems[0]!.inspectionEvidence={...evidence,ahuObservationState:"assumed"} as unknown as typeof invalid.ventSystems[number]["inspectionEvidence"];await expect(din16798SnapshotToSqliteDatabase(invalid)).rejects.toThrow();
});

test("DIN16798 specific cooling evidence survives independent schema and SQLite",async()=>{
 const neutral={coolingSpecificLoadWm2:45,coolingSpecificCapacityWm2:60,coolingSpecificAreaBasis:"Net conditioned area A-1",coolingLoadReference:"Load assessment L-1",coolingCapacityReference:"Equipment inventory I-1"};
 const validate=new Ajv({strict:false}).compile(schema),evidence={...inspectionFixture,...neutral};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence={...evidence,coolingSpecificLoadWm2:binary64(45),coolingSpecificCapacityWm2:binary64(60)} as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT count(*) AS count FROM din16798_inspection_airflow WHERE kind IN ('coolingSpecificLoadWm2','coolingSpecificCapacityWm2')").get()).toEqual({count:2});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...evidence,coolingSpecificLoadWm2:-1}}]})).toBe(false);
});

test("DIN16798 meter recommendations survive independent schema and SQLite",async()=>{
 const fields={meterPresence:"present",meterRecords:"unavailable",meterUseConsistency:"notAssessed",meterEvidenceReference:"Meter survey M-1",meterRecordingRecommendation:"Record readings regularly",meterReductionRecommendation:null};
 const evidence={...inspectionFixture,...fields};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='meterRecordingRecommendation'").get()).toEqual({value:fields.meterRecordingRecommendation});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...evidence,meterRecords:"assumed"}}]})).toBe(false);
 expect(()=>parseDin16798VentilationInspectionEvidence({...evidence,meterRecords:"assumed"})).toThrow();
 const invalid=ownedFixture();invalid.ventSystems[0]!.inspectionEvidence={...evidence,meterRecords:"assumed"} as unknown as typeof invalid.ventSystems[number]["inspectionEvidence"];await expect(din16798SnapshotToSqliteDatabase(invalid)).rejects.toThrow();
});

test("DIN16798 refrigeration parameter evidence survives schema and SQLite",async()=>{
 const fields={refrigerationParameterAssessment:"identified",refrigerationParameters:"Evaporator inlet and outlet temperatures",refrigerationParameterReference:"Inspection I-51"};
 const evidence={...inspectionFixture,...fields};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='refrigerationParameters'").get()).toEqual({value:fields.refrigerationParameters});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...evidence,refrigerationParameterAssessment:"measured"}}]})).toBe(false);
});

test("refrigeration parameter reporting scope matches independent SQLite",async()=>{
 const rows=(await Bun.file(new URL("../../../../🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/refrigeration-parameters.tsv",import.meta.url)).text()).trimEnd().split("\n").slice(1);const db=new Database(":memory:");try{const query=db.query("SELECT CASE WHEN ?1 = 'method2' AND (length(trim(?2)) > 0 OR length(trim(?3)) > 0 OR length(trim(?4)) > 0) THEN 'info' ELSE 'absent' END AS result");for(const row of rows){const [method,assessment,parameters,reference,expected]=row.split("\t");expect(query.get(method,assessment,parameters,reference)).toEqual({result:expected})}}finally{db.close()}
});

test("DIN16798 cooling sizing assessment survives schema and SQLite",async()=>{
 const fields={coolingSizingApplicability:"applicable",coolingSizingScope:"Building A conditioned area",coolingSizingMethod:"Documented design review",coolingSizingFactors:"Peak load and equipment duty at design conditions",coolingSizingConclusion:"Inspector judged capacity suitable",coolingSizingUncertainty:"Load estimate uncertainty 10 percent",coolingSizingInspector:"Engineer E-52",coolingSizingReference:"Sizing review S-52"};
 const evidence={...inspectionFixture,...fields};const validate=new Ajv({strict:false}).compile(schema);expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence);
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=evidence as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);try{expect(db.query("SELECT value FROM din16798_inspection_optional_text WHERE kind='coolingSizingConclusion'").get()).toEqual({value:fields.coolingSizingConclusion});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected)}finally{db.close()}
 expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:{...evidence,coolingSizingApplicability:"assumed"}}]})).toBe(false);
});

test("cooling sizing decisions match independent SQLite",async()=>{
 const rows=(await Bun.file(new URL("../../../../🧬️schema/💡️inferences/⚖️checks/🔎️part-17-inspection/🧾️report/cooling-sizing.tsv",import.meta.url)).text()).trimEnd().split("\n").slice(1);const db=new Database(":memory:");try{const query=db.query("SELECT CASE WHEN ?1 != 'method2' THEN 'absent' WHEN ?2 IN ('applicable','notApplicable') AND length(trim(?3))>0 AND length(trim(?5))>0 AND length(trim(?7))>0 AND length(trim(?8))>0 AND length(trim(?9))>0 AND length(trim(?4))>0 AND length(trim(?6))>0 THEN 'info' ELSE 'unverified' END AS result");for(const row of rows){const c=row.split("\t");expect(query.get(...c.slice(0,9))).toEqual({result:c[9]})}}finally{db.close()}
});

test("DIN16798 every optional inspection field and every recorded choice survive schema and SQLite",async()=>{
 const properties=schema.$defs.VentilationInspectionEvidence.properties as Record<string,{type?:readonly string[]|string;anyOf?:readonly {enum?:readonly string[]}[]}>,names=Object.keys(properties),added=names.slice(names.indexOf("filterFindings")+1);expect(added.length).toBe(93);
 const validate=new Ajv({strict:false}).compile(schema),choice=(name:string)=>properties[name]!.anyOf?.[0]!.enum,choices=Math.max(...added.map(name=>choice(name)?.length??0));
 for(let round=0;round<choices;round++){
  const fields=Object.fromEntries(added.map((name,index)=>{const values=choice(name);return[name,values?values[round%values.length]!:properties[name]!.type!.includes("string")?`${name} ${round}`:index+1]}));
  const evidence={...inspectionFixture,...fields};expect(validate({...fixture,ventSystems:[{...fixture.ventSystems[0],inspectionEvidence:evidence}]})).toBe(true);expect(parseDin16798VentilationInspectionEvidence(evidence)).toEqual(evidence as never);
  const owned=Object.fromEntries(Object.entries(evidence).map(([name,value])=>[name,typeof value==="number"&&name!=="onSiteMeasurementCount"?binary64(value):value]));
  const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence=owned as typeof expected.ventSystems[number]["inspectionEvidence"];const bytes=await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected)),db=Database.deserialize(bytes);
  try{expect(db.query("SELECT count(*) AS n FROM din16798_inspection_optional_text").get()).toEqual({n:86});expect(db.query("SELECT count(*) AS n FROM din16798_inspection_airflow").get()).toEqual({n:6});expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
   for(const name of added.filter(choice)){expect(()=>db.run("UPDATE din16798_inspection_optional_text SET value='assumed' WHERE kind=?",[name])).toThrow();const invalid=structuredClone(expected);(invalid.ventSystems[0]!.inspectionEvidence as unknown as Record<string,string>)[name]="assumed";await expect(din16798SnapshotToSqliteDatabase(invalid)).rejects.toThrow()}
  }finally{db.close()}
 }
});

/** 🚦️ An independent SQLite engine accepts every word the JSON schema lists for a choice and refuses an unknown one, in every choice and every kind column. */
test("DIN16798 every choice column is closed in the database itself",()=>{
 const db=new Database(":memory:");db.run("PRAGMA foreign_keys=OFF");db.run(DIN16798_SQLITE_SCHEMA);
 const columnsOf=(table:string)=>db.query(`PRAGMA table_info(${table})`).all()as{name:string;type:string}[];
 const insert=(table:string,given:Record<string,string>)=>{
  const columns=columnsOf(table);db.run(`DELETE FROM ${table}`);
  db.query(`INSERT INTO ${table} (${columns.map(({name})=>name).join()}) VALUES (${columns.map(()=>"?").join()})`).run(...columns.map(({name,type})=>given[name]??(type==="TEXT"?"text":1)));
 };
 const tables:Record<string,string>={root:"din16798_document",UnoccupiedVentilation:"din16798_unoccupied_ventilation",SteadyPressurePath:"din16798_steady_pressure_path",VentilationInspectionEvidence:"din16798_inspection_evidence"};
 const siblings:Record<string,Record<string,string>>={din16798_inspection_evidence:{original_documents:"unknown",subsequent_alterations:"unknown"}};
 type Property={enum?:readonly string[];anyOf?:readonly {enum?:readonly string[]}[]};
 const owners=[["root",schema.properties],...Object.entries(schema.$defs).map(([name,owner])=>[name,"properties"in owner?owner.properties:{}])]as[string,Record<string,Property>][];
 const choices=owners.flatMap(([owner,properties])=>Object.entries(properties).flatMap(([name,property])=>{
  const words=property.enum??property.anyOf?.find(option=>option.enum)?.enum,column=name.replace(/[A-Z]/g,letter=>"_"+letter.toLowerCase());if(!words)return[];
  const table=tables[owner];if(!table)throw Error(`No table is known for the choice ${owner}.${name}`);
  return[columnsOf(table).some(({name})=>name===column)?{table,column,words,fixed:siblings[table]??{}}:{table:"din16798_inspection_optional_text",column:"value",words,fixed:{kind:name}}];
 }));
 const kinds=["din16798_local_thermal_measurement","din16798_inspection_airflow","din16798_inspection_optional_text","din16798_monthly_fan_measurement"];
 try{
  expect(choices.length).toBe(24);
  for(const{table,column,words,fixed}of choices){
   for(const word of words)insert(table,{...fixed,[column]:word});
   expect(()=>insert(table,{...fixed,[column]:"assumed"}),`${table}.${column} ${JSON.stringify(fixed)}`).toThrow("CHECK constraint failed");
  }
  for(const table of kinds)expect(()=>insert(table,{kind:"assumed"}),`${table}.kind`).toThrow("CHECK constraint failed");
 }finally{db.close()}
});

test("DIN16798 a lone cooling sizing record survives SQLite",async()=>{
 const expected=ownedFixture();expected.ventSystems[0]!.inspectionEvidence={...inspectionEvidence,coolingSizingReference:"Sizing review S-52"};
 expect(await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din16798SnapshotToSqliteDatabase(expected))))).toEqual(expected);
});
