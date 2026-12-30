import pvMonthlyFixture from "./🧫️fixtures/pv-monthly.json" with { type: "json" };
import cogenerationFixture from "./🧫️fixtures/cogeneration.json" with { type: "json" };
import windFixture from "./🧫️fixtures/wind-production.json" with { type: "json" };
import facadeFixture from "./🧫️fixtures/facade-daylight.json" with { type: "json" };
import roomIndexFixture from "./🧫️fixtures/lighting-room-index.json" with { type: "json" };
import * as sqliteOwner from "../🟦️.ts";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import { parseDin18599Diff } from "../../../../🧬️schema/🔺️diff/🟦️.ts";
import { parseDin18599Mutation, type Din18599Mutation } from "../../../../🧬️schema/🧬️mutations/🟦️.ts";
import choices from "./🧫️fixtures/🛂️choices.json";
import schema from "../../../../🧬️schema/📸️snapshot/🔣️.json";
import * as snapshot from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import { parseDin18599Artifact } from "../../../../🧬️schema/🟦️.ts";
import {Database} from "bun:sqlite";
import {Buffer} from "node:buffer";
import controls from "./🧫️fixtures/🎛️control.json";
import words from "./🧫️fixtures/🔢️binary64.json";
import { DIN18599_SQLITE_SCHEMA, din18599SnapshotToSqliteDatabase, din18599SnapshotFromSqliteDatabase, type Din18599SqliteSnapshot } from "../🟦️.ts";
import {binary64,type Binary64} from "@semio-tech/framework/value/ieee754";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
test("DIN18599 cogeneration evidence uses distinct set clear and untouched wire states",async()=>{
 const document={...fixture,renewables:{...fixture.renewables,heatLedCogeneration:cogenerationFixture}};
 expect(new Ajv({strict:false}).compile(schema)(document)).toBe(true);
 expect(parseDin18599Artifact(document).renewables.heatLedCogeneration).toEqual(cogenerationFixture);
 expect(parseDin18599Mutation({mutation:"updateRenewables",newRenewables:document.renewables})).toEqual({mutation:"updateRenewables",newRenewables:document.renewables});
 const diff=await Bun.file(new URL("../../../../🧪️tests/🧫️fixtures/🧬️mutations/☀️update-renewables/✅apply/🔣️.diff.json",import.meta.url)).json();
 for(const value of [null,{value:null},{value:cogenerationFixture}]) {
  diff.renewables.heatLedCogeneration=value;
  expect(parseDin18599Diff(diff).renewables!.heatLedCogeneration).toEqual(value);
 }
});
test("DIN18599 cogeneration evidence survives independent SQLite and clearing",async()=>{
 const expected=ownedFixture(), e=cogenerationFixture;
 expected.renewables.heatLedCogeneration={heatLed:e.heatLed,annualDeliveredHeatKwh:binary64(e.annualDeliveredHeatKwh),networkEfficiency:binary64(e.networkEfficiency),cogenerationHeatShare:binary64(e.cogenerationHeatShare),electricityToHeatRatio:binary64(e.electricityToHeatRatio),cogenerationTotalEfficiency:binary64(e.cogenerationTotalEfficiency),peakHeatEfficiency:binary64(e.peakHeatEfficiency),reference:e.reference};
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  expect(db.query("SELECT reference FROM din18599_cogeneration").get()).toEqual({reference:e.reference});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.exec("PRAGMA foreign_keys=OFF; UPDATE din18599_cogeneration SET renewables_id=2");
  await expect(din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();
 } finally {db.close()}
 expected.renewables.heatLedCogeneration!.networkEfficiency={bits:0x7ff8000000000001n};
 const exactBytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const exactDb=Database.deserialize(exactBytes,{safeIntegers:true});
 try {
  expect(exactDb.query("SELECT network_efficiency_ieee754_bits AS bits, network_efficiency_ieee754_class AS class FROM din18599_cogeneration").get()).toEqual({bits:0x7ff8000000000001n,class:"nan"});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(exactDb.serialize())))).toEqual(expected);
 } finally {exactDb.close()}
 expected.renewables.heatLedCogeneration=null;
 expect((await din18599SnapshotFromSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected))).renewables.heatLedCogeneration).toBeNull();
});
test("DIN18599 occupancy profile survives independent SQLite and clearing",async()=>{
 const expected=ownedFixture();
 expected.zones[0]!.occupancyProfile="lectureHallAuditorium2018";
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  expect(db.query("SELECT occupancy_profile AS profile FROM din18599_zone WHERE ordinal=0").get()).toEqual({profile:"lectureHallAuditorium2018"});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  expect(()=>db.exec("UPDATE din18599_zone SET occupancy_profile='unknown' WHERE ordinal=0")).toThrow();
 } finally {db.close()}
 expected.zones[0]!.occupancyProfile=null;
 const cleared=await din18599SnapshotFromSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 expect(cleared.zones[0]!.occupancyProfile).toBeNull();
});
test("DIN18599 zone lighting preserves exact nonfinite words",async()=>{
 const expected=ownedFixture(),value={bits:0x7ff8000000000001n},zone=expected.zones[0]!;
 zone.facadeDaylight={roomDepthM:value,roomWidthM:value,openingWidthM:value,lintelHeightM:value,workPlaneHeightM:value,allowExtendedDepth:false,reference:"Drawing"};
 zone.lightingRoomIndex={roomLengthM:value,roomWidthM:value,luminaireHeightM:value,workPlaneHeightM:value,reference:"Plan"};
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  expect(db.query("SELECT room_depth_ieee754_bits AS bits,room_depth_ieee754_class AS class FROM din18599_facade_daylight").get()).toEqual({bits:BigInt.asIntN(64,value.bits),class:"nan"});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
 } finally {db.close()}
});
test("DIN18599 independent zone lighting evidence survives SQLite",async()=>{
 const document={...fixture,zones:fixture.zones.map((zone,index)=>index===0?{...zone,facadeDaylight:facadeFixture,lightingRoomIndex:roomIndexFixture}:zone)};
 expect(parseDin18599Artifact(document).zones[0]!.facadeDaylight).toEqual(facadeFixture);
 expect(parseDin18599Artifact(document).zones[0]!.lightingRoomIndex).toEqual(roomIndexFixture);
 const expected=ownedFixture(), zone=expected.zones[0]!, a=facadeFixture, b=roomIndexFixture;
 zone.facadeDaylight={...a,roomDepthM:binary64(a.roomDepthM),roomWidthM:binary64(a.roomWidthM),openingWidthM:binary64(a.openingWidthM),lintelHeightM:binary64(a.lintelHeightM),workPlaneHeightM:binary64(a.workPlaneHeightM)};
 zone.lightingRoomIndex={...b,roomLengthM:binary64(b.roomLengthM),roomWidthM:binary64(b.roomWidthM),luminaireHeightM:binary64(b.luminaireHeightM),workPlaneHeightM:binary64(b.workPlaneHeightM)};
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  expect(db.query("SELECT zone_id,reference FROM din18599_facade_daylight").get()).toEqual({zone_id:1n,reference:a.reference});
  expect(db.query("SELECT zone_id,reference FROM din18599_lighting_room_index").get()).toEqual({zone_id:1n,reference:b.reference});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.run("UPDATE din18599_facade_daylight SET zone_id=99");
  await expect(din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow();
 } finally {db.close()}
});
test("DIN18599 wind fields preserve an exact nonfinite IEEE word",async()=>{
 const expected=ownedFixture(), value={bits:0x7ff8000000000001n};
 expected.renewables.windProduction={nearBuilding:true,hubHeightM:value,heightExponent:value,ratedPowerKw:value,windSpeedAt10mMps:Array(12).fill(value),windSource:"weather",powerSource:"curve",powerClasses:[{upperMps:value,netPowerKw:value},{upperMps:null,netPowerKw:value}]};
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  const row=db.query("SELECT hub_height_m_ieee754_bits AS bits,hub_height_m_ieee754_class AS class FROM din18599_wind_production").get();
  expect(row).toEqual({bits:BigInt.asIntN(64,value.bits),class:"nan"});
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
 } finally {db.close()}
});
test("DIN18599 wind evidence survives owned SQLite round trip",async()=>{
 const document={...fixture,renewables:{...fixture.renewables,windProduction:windFixture}};
 expect(new Ajv({strict:false}).validate(schema,document)).toBe(true);
 expect(snapshot.parseDin18599Snapshot(document).renewables.windProduction).toEqual(windFixture);
 expect(parseDin18599Artifact(document).renewables.windProduction).toEqual(windFixture);
 expect(new Ajv({strict:false}).validate(schema,{...document,renewables:{...document.renewables,windProduction:{...windFixture,windSpeedAt10mMps:[1]}}})).toBe(false);
 const expected=ownedFixture(), w=windFixture;
 expected.renewables.windProduction={...w,hubHeightM:binary64(w.hubHeightM),heightExponent:binary64(w.heightExponent),ratedPowerKw:binary64(w.ratedPowerKw),windSpeedAt10mMps:w.windSpeedAt10mMps.map(binary64),powerClasses:w.powerClasses.map(row=>({upperMps:row.upperMps===null?null:binary64(row.upperMps),netPowerKw:binary64(row.netPowerKw)}))};
 const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
 const db=Database.deserialize(bytes,{safeIntegers:true});
 try {
  expect(db.query("SELECT COUNT(*) AS n FROM din18599_wind_month").get()).toEqual({n:12n});
  expect(db.query("SELECT ordinal, upper_mps FROM din18599_wind_class ORDER BY ordinal").all()).toEqual([{ordinal:0n,upper_mps:5},{ordinal:1n,upper_mps:10},{ordinal:2n,upper_mps:null}]);
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
  db.run("DELETE FROM din18599_wind_month WHERE id=7");
  await expect(din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow("twelve months");
 } finally {db.close()}
 expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
});
test("DIN18599 owned exact wire parser refuses every unknown native choice",()=>{for(const field of ["buildingCategory","attachment","useClass","method","automationClass","constructionState"] as const)expect(()=>snapshot.parseDin18599Snapshot({...fixture,[field]:"unknown"})).toThrow();expect(()=>snapshot.parseDin18599Snapshot({...fixture,zones:[{...fixture.zones[0],usageProfile:"unknown"}]})).toThrow();for(const field of ["kind","adjacency"])expect(()=>snapshot.parseDin18599Snapshot({...fixture,elements:[{...fixture.elements[0],[field]:"unknown"}]})).toThrow()});
test("DIN18599 owned exact wire parser refuses every unsigned32 occupant counterexample",()=>{for(const occupants of choices.invalidUnsigned32)expect(()=>snapshot.parseDin18599Snapshot({...fixture,zones:[{...fixture.zones[0],occupants}]})).toThrow()});

test("DIN18599 validates and persists the unsigned dwelling count",async()=>{
 const ajv=new Ajv({strict:false});for(const dwellingCount of choices.invalidUnsigned32){
  const invalid={...fixture,dhw:{...fixture.dhw,dwellingCount}};
  expect(()=>snapshot.parseDin18599Snapshot(invalid)).toThrow();
  expect(ajv.validate(schema,invalid)).toBe(false);
 }
 for(const dwellingCount of [0,2,4294967295]){
  expect(snapshot.parseDin18599Snapshot({...fixture,dhw:{...fixture.dhw,dwellingCount}}).dhw.dwellingCount).toBe(dwellingCount);
  const expected=ownedFixture();expected.dhw.dwellingCount=dwellingCount;
  const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
  const database=Database.deserialize(bytes,{safeIntegers:true});
  try{expect(database.query("SELECT dwelling_count FROM din18599_dhw").get()).toEqual({dwelling_count:BigInt(dwellingCount)})}finally{database.close()}
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
 }
});
test("DIN18599 complete neutral snapshot agrees with independent JSON schema",()=>{expect(new Ajv({strict:false}).validate(schema,fixture)).toBe(true)});
test("DIN18599 omitted air evidence becomes an explicit null through wire and SQLite",async()=>{
 const {airTreatmentEvidence: _airTreatmentEvidence,...omitted}=fixture;
 expect(new Ajv({strict:false}).validate(schema,omitted)).toBe(true);
 expect(snapshot.parseDin18599Snapshot(omitted).airTreatmentEvidence).toBeNull();
 const expected=ownedFixture();
 expect((await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected))))).airTreatmentEvidence).toBeNull();
});
test("DIN18599 owning facade exposes both semantic SQLite directions",()=>{expect(Object.hasOwn(sqliteOwner,"din18599SnapshotToSqliteDatabase")).toBe(true);expect(Object.hasOwn(sqliteOwner,"din18599SnapshotFromSqliteDatabase")).toBe(true)});
test("DIN18599 schema owns every closed choice and native occupant width",()=>{const ajv=new Ajv({strict:false});for(const field of ["buildingCategory","attachment","useClass","method","automationClass","constructionState"] as const){for(const value of choices[field])expect(ajv.validate(schema,{...fixture,[field]:value})).toBe(true);expect(ajv.validate(schema,{...fixture,[field]:"unknown"})).toBe(false)}for(const occupants of choices.invalidUnsigned32)expect(ajv.validate(schema,{...fixture,zones:[{...fixture.zones[0],occupants}]})).toBe(false)});

function ownedFixture():Din18599SqliteSnapshot{
 const f=structuredClone(fixture);return{...f,airTreatmentEvidence:null,buildingCategory:f.buildingCategory as Din18599SqliteSnapshot["buildingCategory"],attachment:f.attachment as Din18599SqliteSnapshot["attachment"],useClass:f.useClass as Din18599SqliteSnapshot["useClass"],method:f.method as Din18599SqliteSnapshot["method"],automationClass:f.automationClass as Din18599SqliteSnapshot["automationClass"],constructionState:f.constructionState as Din18599SqliteSnapshot["constructionState"],netFloorAreaM2:binary64(f.netFloorAreaM2),heatedVolumeM3:binary64(f.heatedVolumeM3),gegQpFactor:binary64(f.gegQpFactor),deltaUWbWM2k:binary64(f.deltaUWbWM2k),zones:f.zones.map(z=>({...z,usageProfile:z.usageProfile as Din18599SqliteSnapshot["zones"][number]["usageProfile"],areaM2:binary64(z.areaM2),volumeM3:binary64(z.volumeM3),thetaIHeatC:binary64(z.thetaIHeatC),thetaICoolC:binary64(z.thetaICoolC),internalGainsWM2:binary64(z.internalGainsWM2),lightingPowerWM2:binary64(z.lightingPowerWM2),thermalMassClass:z.thermalMassClass as Din18599SqliteSnapshot["zones"][number]["thermalMassClass"],fanSchedule:z.fanSchedule as Din18599SqliteSnapshot["zones"][number]["fanSchedule"],cWirkWhM2k:binary64(z.cWirkWhM2k)})),elements:f.elements.map(e=>({...e,kind:e.kind as Din18599SqliteSnapshot["elements"][number]["kind"],adjacency:e.adjacency as Din18599SqliteSnapshot["elements"][number]["adjacency"],areaM2:binary64(e.areaM2),uValueWM2k:binary64(e.uValueWM2k),orientationDeg:binary64(e.orientationDeg),tiltDeg:binary64(e.tiltDeg),gValue:binary64(e.gValue),fc:binary64(e.fc),transparentAreaRatio:e.transparentAreaRatio===null?null:binary64(e.transparentAreaRatio)})),heating:{...f.heating,generationEfficiency:binary64(f.heating.generationEfficiency),distributionEfficiency:binary64(f.heating.distributionEfficiency),storageEfficiency:binary64(f.heating.storageEfficiency),transferEfficiency:binary64(f.heating.transferEfficiency)},dhw:{...f.dhw,specificDemandKwhPersonA:binary64(f.dhw.specificDemandKwhPersonA),storageLossKwhA:binary64(f.dhw.storageLossKwhA),distributionLossKwhA:binary64(f.dhw.distributionLossKwhA)},ventilation:{airflowM3H:binary64(f.ventilation.airflowM3H),heatRecoveryEta:binary64(f.ventilation.heatRecoveryEta),fanPowerW:binary64(f.ventilation.fanPowerW)},cooling:{plant:{...f.cooling.plant,eer:binary64(f.cooling.plant.eer)}},lighting:{controlFactor:binary64(f.lighting.controlFactor)},renewables:{pvAreaM2:binary64(f.renewables.pvAreaM2),pvEfficiency:binary64(f.renewables.pvEfficiency),solarThermalKwhA:binary64(f.renewables.solarThermalKwhA),pvMonthly:null,windProduction:null,heatLedCogeneration:null},climate:{thetaEC:f.climate.thetaEC.map(value=>binary64(value)),gHWM2:f.climate.gHWM2.map(value=>binary64(value))}};
}
function nativeWord(value:number):bigint{const b=Buffer.alloc(8);b.writeDoubleBE(value);return b.readBigUInt64BE()}
function setEveryWord(s:Din18599SqliteSnapshot,v:Binary64):void{s.netFloorAreaM2=v;s.heatedVolumeM3=v;s.gegQpFactor=v;s.deltaUWbWM2k=v;for(const z of s.zones){z.areaM2=v;z.volumeM3=v;z.thetaIHeatC=v;z.thetaICoolC=v;z.internalGainsWM2=v;z.lightingPowerWM2=v;z.cWirkWhM2k=v}for(const e of s.elements){e.areaM2=v;e.uValueWM2k=v;e.orientationDeg=v;e.tiltDeg=v;e.gValue=v;e.fc=v;e.transparentAreaRatio=v}s.heating.generationEfficiency=v;s.heating.distributionEfficiency=v;s.heating.storageEfficiency=v;s.heating.transferEfficiency=v;s.dhw.specificDemandKwhPersonA=v;s.dhw.storageLossKwhA=v;s.dhw.distributionLossKwhA=v;s.ventilation.airflowM3H=v;s.ventilation.heatRecoveryEta=v;s.ventilation.fanPowerW=v;if(s.cooling.plant)s.cooling.plant.eer=v;s.lighting.controlFactor=v;s.renewables.pvAreaM2=v;s.renewables.pvEfficiency=v;s.renewables.solarThermalKwhA=v;s.climate.thetaEC.fill(v);s.climate.gHWM2.fill(v)}
test("DIN18599 fan schedules survive the SQLite projection",async()=>{for(const fanSchedule of [null,"individualOffice2018","groupOffice2018","classroomOrKindergarten2018"] as const){const expected=ownedFixture();expected.zones[0]!.fanSchedule=fanSchedule;const database=await din18599SnapshotToSqliteDatabase(expected);expect(await din18599SnapshotFromSqliteDatabase(database)).toEqual(expected);const db=Database.deserialize(await exportSqliteDatabase(database));try{expect(db.query("SELECT fan_schedule FROM din18599_zone WHERE id=1").get()).toEqual({fan_schedule:fanSchedule});expect(()=>db.run("UPDATE din18599_zone SET fan_schedule='invalid' WHERE id=1")).toThrow()}finally{db.close()}}});
test("DIN18599 independent SQLite queries building and climate identities and applies complete semantic edits",async()=>{
 expect(DIN18599_SQLITE_SCHEMA).toBe(await Bun.file(new URL("../🗄️.sql",import.meta.url)).text());const expected=ownedFixture(),database=await din18599SnapshotToSqliteDatabase(expected);expect(await din18599SnapshotFromSqliteDatabase(database)).toEqual(expected);const db=Database.deserialize(await exportSqliteDatabase(database));try{expect(db.query("PRAGMA integrity_check").get()).toEqual({integrity_check:"ok"});expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);expect(db.query("SELECT e.ordinal AS element,z.ordinal AS zone,e.u_value_w_m2k FROM din18599_element e JOIN din18599_zone z ON z.logical_id=e.zone_logical_id WHERE e.id=1 ORDER BY z.ordinal").all()).toEqual([{element:0,zone:0,u_value_w_m2k:1.125},{element:0,zone:1,u_value_w_m2k:1.125}]);expect(db.query("SELECT zone_logical_id FROM din18599_element WHERE id=2").get()).toEqual({zone_logical_id:"missing zone"});expect(db.query("SELECT child_id,artifact_id,artifact_kind,standard,subset FROM din18599_climate_child").get()).toEqual({child_id:fixture.climateTable.childId,artifact_id:fixture.climateTable.target.artifactId,artifact_kind:fixture.climateTable.target.dialect.artifactKind,standard:fixture.climateTable.target.dialect.standard,subset:fixture.climateTable.target.dialect.subset});expect(db.query("SELECT id,theta_e_c,g_h_w_m2 FROM din18599_climate_month ORDER BY id").all()).toEqual(fixture.climate.thetaEC.map((theta,month)=>({id:month+1,theta_e_c:theta,g_h_w_m2:fixture.climate.gHWM2[month]})));
  db.run("UPDATE din18599_heating SET generation_efficiency=0.75,generation_efficiency_ieee754_bits=?,generation_efficiency_ieee754_class='finite',energy_carrier='Geändert 世界'",[BigInt.asIntN(64,nativeWord(0.75))]);db.run("UPDATE din18599_zone SET occupants=4294967294 WHERE id=1");db.run("UPDATE din18599_climate_child SET artifact_id='changed-climate',subset='changed-subset'");db.run("DELETE FROM din18599_cooling_plant");expected.heating.generationEfficiency={bits:nativeWord(0.75)};expected.heating.energyCarrier="Geändert 世界";expected.zones[0]!.occupants=4294967294;expected.climateTable.target.artifactId="changed-climate";expected.climateTable.target.dialect.subset="changed-subset";expected.cooling.plant=null;expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}
});
for(const text of words.ieee754Binary64Bits)test(`DIN18599 every numeric field retains independent word ${text}`,async()=>{const expected=ownedFixture(),v={bits:BigInt(text)};setEveryWord(expected,v);const db=Database.deserialize(await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected)),{safeIntegers:true});try{const b=Buffer.alloc(8);b.writeBigUInt64BE(v.bits);const scalar=b.readDoubleBE();let checked=0;for(const name of ["document","zone","element","heating","dhw","ventilation","cooling_plant","lighting","renewables"]){const table=`din18599_${name}`,columns=db.query(`PRAGMA table_info(${table})`).all() as {name:string}[];for(const column of columns.filter(c=>c.name.endsWith("_ieee754_bits"))){const field=column.name.slice(0,-13);for(const row of db.query(`SELECT ${field} AS value,${column.name} AS bits FROM ${table}`).all() as {value:number|null;bits:bigint}[]){expect(BigInt.asUintN(64,row.bits)).toBe(v.bits);expect(row.value).toBe(Number.isNaN(scalar)?null:scalar);checked++}}}expect(checked).toBe(47);expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected)}finally{db.close()}});
for(const field of ["buildingCategory","attachment","useClass","method","automationClass","constructionState"] as const)for(const value of choices[field])test(`DIN18599 retains ${field} ${value}`,async()=>{const expected={...ownedFixture(),[field]:value} as Din18599SqliteSnapshot;expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected))))).toEqual(expected)});
test("DIN18599 preserves every envelope classification through wire and SQLite",async()=>{
 const ajv=new Ajv({strict:false});
 for(const field of ["kind","adjacency"] as const){
  for(const value of choices[field]){
   const neutral={...fixture,elements:[{...fixture.elements[0]!,[field]:value}]};
   expect(ajv.validate(schema,neutral)).toBe(true);
   expect<string>(snapshot.parseDin18599Snapshot(neutral).elements[0]![field]).toBe(value);
   const expected=ownedFixture();
   expected.elements[0]={...expected.elements[0]!,[field]:value};
   const bytes=await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
   const db=Database.deserialize(bytes,{safeIntegers:true});
   try{expect(db.query("SELECT "+field+" AS value FROM din18599_element WHERE id=1").get()).toEqual({value})}finally{db.close()}
   expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
  }
 }
});
test("DIN18599 owns empty domains and absent optional cooling plant independently of mandatory system records",async()=>{const expected={...ownedFixture(),zones:[],elements:[],cooling:{plant:null}},database=await din18599SnapshotToSqliteDatabase(expected);expect(database.tables.map(table=>table.name)).toEqual(choices.tableNames);expect(database.tables.find(table=>table.name==="din18599_cooling_plant")!.rows).toEqual([]);expect(database.tables.find(table=>table.name==="din18599_cooling")!.rows).toHaveLength(1);expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(await exportSqliteDatabase(database)))).toEqual(expected)});
test("DIN18599 refuses malformed choices unsigned widths parents ordinals words and missing mandatory records",async()=>{
 const database=await din18599SnapshotToSqliteDatabase(ownedFixture());const edits=["UPDATE din18599_document SET building_category='unknown'","UPDATE din18599_zone SET occupants=4294967296 WHERE id=1","UPDATE din18599_dhw SET dwelling_count=4294967296 WHERE id=1","UPDATE din18599_zone SET usage_profile='unknown' WHERE id=1","UPDATE din18599_element SET kind='unknown' WHERE id=1","UPDATE din18599_element SET adjacency='unknown' WHERE id=1","UPDATE din18599_element SET transparent_area_ratio=0.7,transparent_area_ratio_ieee754_bits=NULL,transparent_area_ratio_ieee754_class='finite' WHERE id=1","UPDATE din18599_zone SET ordinal=0 WHERE id=2","UPDATE din18599_element SET ordinal=99 WHERE id=1","UPDATE din18599_document SET net_floor_area_m2_ieee754_class='nan'",...["climate_child","climate_month","zone","element","heating","dhw","ventilation","cooling","lighting","renewables"].map(name=>`UPDATE din18599_${name} SET document_id=99 WHERE id=1`),"DELETE FROM din18599_climate_month WHERE id=12","UPDATE din18599_cooling_plant SET cooling_id=99","UPDATE din18599_stated_zero SET document_id=2","UPDATE din18599_stated_zero SET ordinal=1 WHERE ordinal=0","UPDATE din18599_stated_zero SET path='dhw.storageLossKwhA'",...["document","climate_child","climate_month","heating","dhw","ventilation","cooling","lighting","renewables"].map(name=>`DELETE FROM din18599_${name}`)];for(const sql of edits){const db=Database.deserialize(await exportSqliteDatabase(database));try{db.run("PRAGMA ignore_check_constraints=ON");db.run(sql);await expect(din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).rejects.toThrow()}finally{db.close()}}await expect(din18599SnapshotToSqliteDatabase(ownedFixture(),{maxRows:1})).rejects.toThrow();await expect(din18599SnapshotFromSqliteDatabase(database,{maxValueBytes:0})).rejects.toThrow();
});
/** 🚦️ An independent SQLite engine refuses an unknown word in every choice column, and the list holds every choice of the published JSON schema. */
test("DIN18599 independent SQLite refuses an unknown word in every choice column",async()=>{
 const expected=ownedFixture();
 expected.renewables.pvMonthly={meanPeakPowerKw:binary64(pvMonthlyFixture.meanPeakPowerKw),performanceFactor:binary64(pvMonthlyFixture.performanceFactor),planeIrradiationKwhM2:pvMonthlyFixture.planeIrradiationKwhM2.map(binary64),operatingMode:"siteUse"};
 expected.thermalBridgeCorrection={category:"B",coverageConfirmed:true,bridges:[]};
 expected.airTreatmentEvidence={period:"07",process:"cooling",indicatorKwhPerM3H:binary64(0.15),airflowM3H:binary64(500),indicatorReference:"July",airflowReference:"report",scope:"nonResidentialMechanicalOutsideAir"};
 const db=Database.deserialize(await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected)));
 try{for(const[table,column]of choices.choiceColumns)expect(()=>db.run("UPDATE "+table+" SET "+column+"='unknown'"),table+"."+column).toThrow("CHECK constraint failed");}finally{db.close()}
 const closed=(node:unknown):number=>node&&typeof node==="object"?Number("enum"in node||"const"in node)+Object.values(node).reduce((sum:number,child)=>sum+closed(child),0):0;
 expect(choices.choiceColumns).toHaveLength(closed(schema.$defs));
});
test("DIN18599 expensive nested operations support initial cancellation and bounded large text",async()=>{
 const expected=ownedFixture(),initial=new AbortController();initial.abort();await expect(din18599SnapshotToSqliteDatabase(expected,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");const database=await din18599SnapshotToSqliteDatabase(expected);await expect(din18599SnapshotFromSqliteDatabase(database,{signal:initial.signal})).rejects.toHaveProperty("kind","canceled");expected.zones=Array.from({length:controls.entityCount},()=>({...expected.zones[0]!}));const large=await din18599SnapshotToSqliteDatabase(expected);for(const phase of ["projectSnapshot","reconstructSnapshot"] as const){const c=new AbortController();let reached=false;const options={signal:c.signal,onProgress:(event:{phase:string;completed:number})=>{if(event.phase===phase&&event.completed>=controls.cancelAt){reached=true;c.abort()}}};await expect(phase==="projectSnapshot"?din18599SnapshotToSqliteDatabase(expected,options):din18599SnapshotFromSqliteDatabase(large,options)).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true)}expected.climateTable.childId="x".repeat(controls.largeTextBytes);await expect(din18599SnapshotToSqliteDatabase(expected,{maxValueBytes:controls.largeTextBytes-1})).rejects.toThrow();const c=new AbortController();let reached=false;await expect(din18599SnapshotToSqliteDatabase(expected,{signal:c.signal,onProgress:event=>{if(event.phase==="projectSnapshot"&&event.completed>0&&event.total===0){reached=true;c.abort()}}})).rejects.toHaveProperty("kind","canceled");expect(reached).toBe(true);
});

import NormSemanticAjv from "ajv/dist/2020.js";
import normSemanticContract from "./🧫️fixtures/🎛️semantic.json";

import {din18599SnapshotToSqliteDatabase as normSemanticProject,din18599SnapshotFromSqliteDatabase as normSemanticRestore} from "../🟦️.ts";
import {exportSqliteDatabase as normSemanticExport,importSqliteDatabase as normSemanticImport} from "@semio-tech/framework/io/sqlite-snapshot";
import {independentSqliteExtent as normIndependentExtent} from "@semio-tech/framework/io/sqlite-snapshot/testing/semantic-extent";
test("DIN18599 complete independent cells preserve copied limits and required empty metadata",async()=>{
 expect(normSemanticContract["schemaBytes"]).toEqual(21634);expect(normSemanticContract["tableWidths"]).toEqual({"din18599_air_treatment":13,"din18599_bridge_correction":4,"din18599_bridge_evidence":14,"din18599_climate_child":7,"din18599_climate_month":8,"din18599_cooling":2,"din18599_cooling_plant":6,"din18599_dhw":13,"din18599_document":19,"din18599_element":30,"din18599_heating":15,"din18599_lighting":5,"din18599_pv_month":5,"din18599_pv_monthly":9,"din18599_renewables":11,"din18599_ventilation":11,"din18599_zone":32,"din18599_wind_production":14,"din18599_wind_month":5,"din18599_wind_class":9,"din18599_facade_daylight":19,"din18599_lighting_room_index":15,"din18599_cogeneration":22,"din18599_stated_zero":5});expect(normSemanticContract["cases"]).toEqual([{"id":"full","rows":27,"valueBytes":2426},{"id":"emptyCollections","rows":21,"valueBytes":1429}]);
 for(const item of normSemanticContract.cases){const source=ownedFixture();if(item.id==="emptyCollections"){source.zones=[];source.elements=[];delete source.statedZeros;}const database=await normSemanticProject(source),bytes=await normSemanticExport(database);expect(normIndependentExtent(bytes)).toEqual({rows:item.rows,valueBytes:item.valueBytes,schemaBytes:normSemanticContract.schemaBytes,tableWidths:normSemanticContract.tableWidths});const limits={maxRows:item.rows,maxValueBytes:item.valueBytes,maxSchemaBytes:normSemanticContract.schemaBytes,maxTables:24,maxColumns:32};expect(await normSemanticProject(source,limits)).toEqual(database);expect(await normSemanticRestore(await normSemanticImport(bytes),limits)).toEqual(source);
  for(const short of[{...limits,maxRows:item.rows-1},{...limits,maxValueBytes:item.valueBytes-1},{...limits,maxSchemaBytes:limits.maxSchemaBytes-1},{...limits,maxTables:15},{...limits,maxColumns:26}]){await expect(normSemanticProject(source,short)).rejects.toThrow();await expect(normSemanticRestore(database,short)).rejects.toThrow();}
 }
});


test("DIN18599 PV evidence round-trips exactly twelve owned calendar months", async () => {
  const document = { ...fixture, renewables: { ...fixture.renewables, pvMonthly: pvMonthlyFixture } };
  const ajv = new Ajv({ strict: false });
  expect(ajv.validate(schema, document)).toBe(true);
  expect(snapshot.parseDin18599Snapshot(document).renewables.pvMonthly).toEqual(pvMonthlyFixture);
  const incomplete = { ...pvMonthlyFixture, planeIrradiationKwhM2: [1] };
  expect(ajv.validate(schema, { ...document, renewables: { ...document.renewables, pvMonthly: incomplete } })).toBe(false);
  expect(() => snapshot.parseDin18599Snapshot({ ...document, renewables: { ...document.renewables, pvMonthly: incomplete } })).toThrow();

  for (const operatingMode of [undefined, "shared"]) {
    const refused = { ...document, renewables: { ...document.renewables, pvMonthly: { ...pvMonthlyFixture, operatingMode } } };
    expect(ajv.validate(schema, JSON.parse(JSON.stringify(refused)))).toBe(false);
    expect(() => snapshot.parseDin18599Snapshot(JSON.parse(JSON.stringify(refused)))).toThrow();
  }

  const expected = ownedFixture();
  expected.renewables.pvMonthly = {
    meanPeakPowerKw: binary64(pvMonthlyFixture.meanPeakPowerKw),
    performanceFactor: binary64(pvMonthlyFixture.performanceFactor),
    planeIrradiationKwhM2: pvMonthlyFixture.planeIrradiationKwhM2.map(binary64),
    operatingMode: "siteUse",
  };
  const bytes = await exportSqliteDatabase(await din18599SnapshotToSqliteDatabase(expected));
  expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes))).toEqual(expected);
  const db = Database.deserialize(bytes);
  try {
    expect(db.query("SELECT mean_peak_power_kw, performance_factor FROM din18599_pv_monthly JOIN din18599_renewables ON renewables_id = din18599_renewables.id").get()).toEqual({
      mean_peak_power_kw: pvMonthlyFixture.meanPeakPowerKw,
      performance_factor: pvMonthlyFixture.performanceFactor,
    });
    expect(db.query("SELECT id, plane_irradiation_kwh_m2 FROM din18599_pv_month ORDER BY id").all()).toEqual(
      pvMonthlyFixture.planeIrradiationKwhM2.map((value, month) => ({ id: month + 1, plane_irradiation_kwh_m2: value })),
    );
    db.run("UPDATE din18599_pv_month SET plane_irradiation_kwh_m2=37.375, plane_irradiation_kwh_m2_ieee754_bits=?, plane_irradiation_kwh_m2_ieee754_class='finite' WHERE id=7", [BigInt.asIntN(64, nativeWord(37.375))]);
    db.run("UPDATE din18599_zone SET fan_schedule='groupOffice2018' WHERE id=1");
    expected.zones[0]!.fanSchedule = "groupOffice2018";
    expected.renewables.pvMonthly.planeIrradiationKwhM2[6] = binary64(37.375);
    db.run("UPDATE din18599_pv_monthly SET operating_mode='fullGridExport' WHERE id=1");
    expected.renewables.pvMonthly.operatingMode = "fullGridExport";
    expect(() => db.run("UPDATE din18599_pv_monthly SET operating_mode='shared' WHERE id=1")).toThrow();
    expect(await din18599SnapshotFromSqliteDatabase(await importSqliteDatabase(new Uint8Array(db.serialize())))).toEqual(expected);
    db.run("DELETE FROM din18599_pv_month WHERE id = 7");
    const truncated = await importSqliteDatabase(new Uint8Array(db.serialize()));
    await expect(din18599SnapshotFromSqliteDatabase(truncated)).rejects.toThrow("twelve calendar months");
  } finally {
    db.close();
  }
});

test("DIN18599 SQLite preserves absent and authored transparent-area ratios",async()=>{
 for(const value of [null,0,0.7,1]){
  const expected=ownedFixture();expected.elements[0]!.transparentAreaRatio=value===null?null:binary64(value);
  const database=await din18599SnapshotToSqliteDatabase(expected);
  expect(await din18599SnapshotFromSqliteDatabase(database)).toEqual(expected);
  const db=Database.deserialize(await exportSqliteDatabase(database));
  try { const row=db.query("SELECT transparent_area_ratio AS value, transparent_area_ratio_ieee754_class AS class FROM din18599_element WHERE id=1").get();expect(row).toEqual({value,class:value===null?null:"finite"});expect(()=>db.run("UPDATE din18599_element SET transparent_area_ratio_ieee754_bits=NULL, transparent_area_ratio_ieee754_class='finite' WHERE id=1")).toThrow(); } finally {db.close()}
 }
});

test("DIN18599 extended bridge evidence survives SQLite exact roundtrip", async () => {
  const wireEvidence = {category:"B",coverageConfirmed:true,bridges:[{id:"reveal",source:"Bavaria guide",lengthM:48.3,actualPsiWMk:0.18,referencePsiWMk:0.07}]} satisfies snapshot.ThermalBridgeCorrectionEvidence;
  expect(snapshot.parseDin18599Snapshot({...fixture,thermalBridgeCorrection:wireEvidence}).thermalBridgeCorrection).toEqual(wireEvidence);
  expect(new Ajv({strict:false}).validate(schema,{...fixture,thermalBridgeCorrection:wireEvidence})).toBe(true);
  const mutation = {mutation:"changeThermalBridgeCorrection",newThermalBridgeCorrection:wireEvidence} satisfies Din18599Mutation;
  expect(parseDin18599Mutation(mutation)).toEqual(mutation);
  const expected = ownedFixture();
  expected.thermalBridgeCorrection = {category:"B",coverageConfirmed:true,bridges:[
    {id:"reveal",source:"Bavaria guide",lengthM:binary64(48.3),actualPsiWMk:binary64(0.18),referencePsiWMk:binary64(0.07)},
    {id:"other",source:"project simulation",lengthM:binary64(2),actualPsiWMk:binary64(-0.02),referencePsiWMk:null},
  ]};
  const database = await din18599SnapshotToSqliteDatabase(expected);
  expect(await din18599SnapshotFromSqliteDatabase(database)).toEqual(expected);
  const db = Database.deserialize(await exportSqliteDatabase(database));
  try { expect(db.query("SELECT logical_id,source,actual_psi_w_mk,reference_psi_w_mk FROM din18599_bridge_evidence ORDER BY ordinal").all()).toEqual([
    {logical_id:"reveal",source:"Bavaria guide",actual_psi_w_mk:0.18,reference_psi_w_mk:0.07},
    {logical_id:"other",source:"project simulation",actual_psi_w_mk:-0.02,reference_psi_w_mk:null},
  ]); } finally { db.close(); }
});


test("DIN18599 documented air treatment survives wire and SQLite", async () => {
 const wire = {period:"07",process:"cooling",indicatorKwhPerM3H:0.15,airflowM3H:500,indicatorReference:"corrected July basis",airflowReference:"design report",scope:"nonResidentialMechanicalOutsideAir"};
 expect(snapshot.parseDin18599Snapshot({...fixture,airTreatmentEvidence:null}).airTreatmentEvidence).toBeNull();
 const blank=ownedFixture(); expect(await din18599SnapshotFromSqliteDatabase(await din18599SnapshotToSqliteDatabase(blank))).toEqual(blank);
 expect(snapshot.parseDin18599Snapshot({...fixture,airTreatmentEvidence:wire}).airTreatmentEvidence).toEqual(wire);
 expect(new Ajv({strict:false}).validate(schema,{...fixture,airTreatmentEvidence:wire})).toBe(true);
 expect(parseDin18599Mutation({mutation:"changeAirTreatmentEvidence",newAirTreatmentEvidence:wire})).toEqual({mutation:"changeAirTreatmentEvidence",newAirTreatmentEvidence:wire});
 expect(parseDin18599Mutation({mutation:"changeAirTreatmentEvidence",newAirTreatmentEvidence:null})).toEqual({mutation:"changeAirTreatmentEvidence",newAirTreatmentEvidence:null});
 expect(parseDin18599Diff({airTreatmentEvidence:{value:wire}}).airTreatmentEvidence).toEqual({value:wire});
 expect(parseDin18599Diff({airTreatmentEvidence:{value:null}}).airTreatmentEvidence).toEqual({value:null});
 const expected=ownedFixture(); expected.airTreatmentEvidence={...wire,indicatorKwhPerM3H:binary64(0.15),airflowM3H:binary64(500)};
 const database=await din18599SnapshotToSqliteDatabase(expected);
 expect(await din18599SnapshotFromSqliteDatabase(database)).toEqual(expected);
 const db=Database.deserialize(await exportSqliteDatabase(database));
 try { expect(db.query("SELECT period,process,indicator,airflow,scope FROM din18599_air_treatment").get()).toEqual({period:"07",process:"cooling",indicator:0.15,airflow:500,scope:"nonResidentialMechanicalOutsideAir"}); } finally {db.close()}
});
