import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, writeFileSync, rmSync, mkdirSync } from "node:fs";
import { registerHooks } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL, fileURLToPath } from "node:url";
import { DatabaseSync } from "node:sqlite";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any");
const ticket = resolve(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS");
const framework = resolve("🧰️framework/📦️packages/🟦️typescript");
const exports = JSON.parse(readFileSync(join(framework, "package.json"), "utf8")).exports;
registerHooks({
  resolve(specifier, context, next) {
    if (specifier === "bun:sqlite") return {url:"data:text/javascript,export { DatabaseSync as Database } from 'node:sqlite'",shortCircuit:true};
    if (specifier === "@semio-tech/norm-js/registry/contract") return {url:pathToFileURL(resolve("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts")).href,shortCircuit:true};
    if (specifier.startsWith("@semio-tech/framework/")) {
      const target = exports["." + specifier.slice("@semio-tech/framework".length)];
      if (typeof target === "string") return {url:pathToFileURL(join(framework,target)).href,shortCircuit:true};
    }
    return next(specifier,context);
  },
  load(url,context,next) {
    if (context.importAttributes?.type === "text") return {format:"module",source:"export default "+JSON.stringify(readFileSync(fileURLToPath(url),"utf8")),shortCircuit:true};
    return next(url,context);
  },
});
const archive = "🚪️io/🪶️sqlite/📸️snapshot";
const fixture = JSON.parse(readFileSync(join(root,archive,"🧪️tests/🧫️fixtures/🔣️.json"),"utf8"));
const pvWire=JSON.parse(readFileSync(join(root,archive,"🧪️tests/🧫️fixtures/pv-monthly.json"),"utf8"));
const {parseDin18599Snapshot}=await import(pathToFileURL(join(root,"🧬️schema/📸️snapshot/🟦️.ts")).href);
for(const fanSchedule of [null,"individualOffice2018","groupOffice2018","classroomOrKindergarten2018"])for(const pvMonthly of [null,pvWire]){const source=structuredClone(fixture);source.zones[0].fanSchedule=fanSchedule;source.renewables.pvMonthly=pvMonthly;const parsed=parseDin18599Snapshot(source);assert.equal(parsed.zones[0].fanSchedule,fanSchedule);assert.deepEqual(parsed.renewables.pvMonthly,pvMonthly)}
function binary(v){const b=Buffer.alloc(8);b.writeDoubleBE(v);return {bits:b.readBigUInt64BE()}}
function convert(o,keys){for(const key of keys)o[key]=binary(o[key])}
convert(fixture,["netFloorAreaM2","heatedVolumeM3","gegQpFactor","deltaUWbWM2k"]);
for(const z of fixture.zones)convert(z,["areaM2","volumeM3","thetaIHeatC","thetaICoolC","internalGainsWM2","lightingPowerWM2","cWirkWhM2k"]);
for(const e of fixture.elements)convert(e,["areaM2","uValueWM2k","orientationDeg","tiltDeg","gValue","fc"]);
convert(fixture.heating,["generationEfficiency","distributionEfficiency","storageEfficiency","transferEfficiency"]);convert(fixture.dhw,["specificDemandKwhPersonA","storageLossKwhA","distributionLossKwhA"]);convert(fixture.ventilation,["airflowM3H","heatRecoveryEta","fanPowerW"]);convert(fixture.cooling.plant,["eer"]);convert(fixture.lighting,["controlFactor"]);convert(fixture.renewables,["pvAreaM2","pvEfficiency","solarThermalKwhA"]);const pv=JSON.parse(readFileSync(join(root,archive,"🧪️tests/🧫️fixtures/pv-monthly.json"),"utf8"));fixture.renewables.pvMonthly={meanPeakPowerKw:binary(pv.meanPeakPowerKw),performanceFactor:binary(pv.performanceFactor),planeIrradiationKwhM2:pv.planeIrradiationKwhM2.map(binary)};fixture.climate.thetaEC=fixture.climate.thetaEC.map(binary);fixture.climate.gHWM2=fixture.climate.gHWM2.map(binary);
const {din18599SnapshotToSqliteDatabase:project,din18599SnapshotFromSqliteDatabase:restore}=await import(pathToFileURL(join(root,archive,"🟦️.ts")).href);
const {exportSqliteDatabase,importSqliteDatabase}=await import("@semio-tech/framework/io/sqlite-snapshot");
const generated=join(ticket,"🗑️generated");mkdirSync(generated,{recursive:true});const work=mkdtempSync(join(generated,"fan-schedule-"));
try { for(const schedule of [null,"individualOffice2018","groupOffice2018","classroomOrKindergarten2018"]) {fixture.zones[0].fanSchedule=schedule;const projection=await project(fixture);assert.deepEqual(await restore(projection),fixture);const file=join(work,"archive.sqlite");writeFileSync(file,await exportSqliteDatabase(projection));const db=new DatabaseSync(file);assert.equal(db.prepare("SELECT fan_schedule FROM din18599_zone WHERE id=1").get().fan_schedule,schedule);assert.throws(()=>db.exec("UPDATE din18599_zone SET fan_schedule='invalid' WHERE id=1"));assert.equal(db.prepare("SELECT count(*) AS n FROM din18599_pv_month").get().n,12);assert.equal(db.prepare("SELECT mean_peak_power_kw FROM din18599_pv_monthly").get().mean_peak_power_kw,pv.meanPeakPowerKw);const changed=37.375,word=BigInt.asIntN(64,binary(changed).bits);db.prepare("UPDATE din18599_pv_month SET plane_irradiation_kwh_m2=?, plane_irradiation_kwh_m2_ieee754_bits=?, plane_irradiation_kwh_m2_ieee754_class='finite' WHERE id=7").run(changed,word);db.exec("UPDATE din18599_zone SET fan_schedule='groupOffice2018' WHERE id=1");db.close();fixture.zones[0].fanSchedule="groupOffice2018";fixture.renewables.pvMonthly.planeIrradiationKwhM2[6]=binary(changed);assert.deepEqual(await restore(await importSqliteDatabase(readFileSync(file))),fixture);}}finally{rmSync(work,{recursive:true,force:true})}
console.log("DIN18599 TypeScript projection and independent SQLite schedule edits passed");

fixture.renewables.pvMonthly=null;fixture.zones[0].fanSchedule="individualOffice2018";
const extentWork=mkdtempSync(join(generated,"extent-"));try{for(const id of ["full","emptyCollections"]){const subject=structuredClone(fixture);if(id==="emptyCollections"){subject.zones=[];subject.elements=[]}const file=join(extentWork,id);writeFileSync(file,await exportSqliteDatabase(await project(subject)));const db=new DatabaseSync(file);let rows=0,valueBytes=0,schemaBytes=0;const tableWidths={};for(const table of db.prepare("SELECT name,sql FROM sqlite_schema WHERE type='table' ORDER BY name").all()){const quote=x=>'"'+x.replaceAll('"','""')+'"';const name=quote(table.name);const columns=db.prepare("PRAGMA table_info("+name+")").all();tableWidths[table.name]=columns.length;schemaBytes+=Buffer.byteLength(table.name)+Buffer.byteLength(table.sql);rows+=db.prepare("SELECT count(*) n FROM "+name).get().n;for(const col of columns){const key=quote(col.name);valueBytes+=db.prepare("SELECT coalesce(sum(CASE typeof("+key+") WHEN 'null' THEN 0 WHEN 'integer' THEN 8 WHEN 'real' THEN 8 WHEN 'text' THEN length(CAST("+key+" AS BLOB)) WHEN 'blob' THEN length("+key+") END),0) n FROM "+name).get().n}}db.close();console.log(JSON.stringify({id,rows,valueBytes,schemaBytes,tableWidths}))}}finally{rmSync(extentWork,{recursive:true,force:true})}


const {parseDin18599Mutation} = await import(pathToFileURL(join(root, "🧬️schema/🧬️mutations/🟦️.ts")).href);
const {parseDin18599ZonesPatch, parseDin18599RenewablesPatch} = await import(pathToFileURL(join(root, "🧬️schema/🔺️diff/🟦️.ts")).href);
const vectors = JSON.parse(readFileSync(join(ticket, "fan-schedule-events-vectors.json"), "utf8"));
for (const {wire, valid} of vectors) {
    if (valid) assert.deepEqual(parseDin18599Mutation(wire), wire);
    else assert.throws(() => parseDin18599Mutation(wire));
}
const zonePatch = {
    labelEn: null, labelDe: null, usageProfile: null, areaM2: null, volumeM3: null,
    thetaIHeatC: null, thetaICoolC: null, occupants: null, internalGainsWM2: null,
    lightingPowerWM2: null, thermalMassClass: null, cWirkWhM2k: null,
};
for (const fanSchedule of [null, {value: null}, {value: "classroomOrKindergarten2018"}]) {
    const patch = {...zonePatch, fanSchedule};
    assert.deepEqual(parseDin18599ZonesPatch(patch), patch);
}
assert.throws(() => parseDin18599ZonesPatch({...zonePatch, fanSchedule: {value: "generic"}}));
for (const pvMonthly of [null, {value: null}, {value: pv}]) {
    const patch = {pvMonthly, pvAreaM2: null, pvEfficiency: null, solarThermalKwhA: null};
    assert.deepEqual(parseDin18599RenewablesPatch(patch), patch);
}
const renewables = {pvAreaM2: 10, pvEfficiency: 0.2, solarThermalKwhA: 0, pvMonthly: pv};
assert.deepEqual(parseDin18599Mutation({mutation: "updateRenewables", newRenewables: renewables}).newRenewables, renewables);
console.log("DIN18599 TypeScript fan and PV mutation and sparse diff readers passed.");
