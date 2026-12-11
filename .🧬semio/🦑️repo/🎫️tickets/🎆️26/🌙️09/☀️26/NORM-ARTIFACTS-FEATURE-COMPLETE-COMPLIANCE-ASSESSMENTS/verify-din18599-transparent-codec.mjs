import assert from 'node:assert/strict';
import { readFileSync, mkdtempSync, writeFileSync, rmSync, mkdirSync } from 'node:fs';
import { registerHooks } from 'node:module';
import { join, resolve } from 'node:path';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { DatabaseSync } from 'node:sqlite';
const root=resolve('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any');
const ticket=resolve('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS');
const framework=resolve('🧰️framework/📦️packages/🟦️typescript');
const exports=JSON.parse(readFileSync(join(framework,'package.json'),'utf8')).exports;
registerHooks({resolve(specifier,context,next){
  if(specifier==='bun:sqlite')return{url:"data:text/javascript,export { DatabaseSync as Database } from 'node:sqlite'",shortCircuit:true};
  if(specifier==='@semio-tech/norm-js/registry/contract')return{url:pathToFileURL(resolve('✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts')).href,shortCircuit:true};
  if(specifier.startsWith('@semio-tech/framework/')){const target=exports['.'+specifier.slice('@semio-tech/framework'.length)];if(typeof target==='string')return{url:pathToFileURL(join(framework,target)).href,shortCircuit:true}}
  return next(specifier,context);
},load(url,context,next){if(context.importAttributes?.type==='text')return{format:'module',source:'export default '+JSON.stringify(readFileSync(fileURLToPath(url),'utf8')),shortCircuit:true};return next(url,context)}});
const archive='🚪️io/🪶️sqlite/📸️snapshot';
const fixture=JSON.parse(readFileSync(join(root,archive,'🧪️tests/🧫️fixtures/🔣️.json'),'utf8'));
function binary(v){const b=Buffer.alloc(8);b.writeDoubleBE(v);return {bits:b.readBigUInt64BE()}}
function convert(o,keys){for(const key of keys)o[key]=binary(o[key])}
convert(fixture,['netFloorAreaM2','heatedVolumeM3','gegQpFactor','deltaUWbWM2k']);
for(const z of fixture.zones)convert(z,['areaM2','volumeM3','thetaIHeatC','thetaICoolC','internalGainsWM2','lightingPowerWM2','cWirkWhM2k']);
for(const e of fixture.elements)convert(e,['areaM2','uValueWM2k','orientationDeg','tiltDeg','gValue','fc']);
convert(fixture.heating,['generationEfficiency','distributionEfficiency','storageEfficiency','transferEfficiency']);convert(fixture.dhw,['specificDemandKwhPersonA','storageLossKwhA','distributionLossKwhA']);convert(fixture.ventilation,['airflowM3H','heatRecoveryEta','fanPowerW']);convert(fixture.cooling.plant,['eer']);convert(fixture.lighting,['controlFactor']);convert(fixture.renewables,['pvAreaM2','pvEfficiency','solarThermalKwhA']);fixture.climate.thetaEC=fixture.climate.thetaEC.map(binary);fixture.climate.gHWM2=fixture.climate.gHWM2.map(binary);
const {din18599SnapshotToSqliteDatabase:project,din18599SnapshotFromSqliteDatabase:restore}=await import(pathToFileURL(join(root,archive,'🟦️.ts')).href);
const {exportSqliteDatabase,importSqliteDatabase}=await import('@semio-tech/framework/io/sqlite-snapshot');
const generated=join(ticket,'🗑️generated');mkdirSync(generated,{recursive:true});const work=mkdtempSync(join(generated,'transparent-codec-'));
try {for(const ratio of [null,0,0.7,1]){
  const subject=structuredClone(fixture);subject.elements[0].transparentAreaRatio=ratio===null?null:binary(ratio);
  const projected=await project(subject);assert.deepEqual(await restore(projected),subject);
  const file=join(work,'archive.sqlite');writeFileSync(file,await exportSqliteDatabase(projected));
  const db=new DatabaseSync(file);const query=db.prepare('SELECT transparent_area_ratio value,transparent_area_ratio_ieee754_bits bits,transparent_area_ratio_ieee754_class class FROM din18599_element WHERE id=1');query.setReadBigInts(true);const row=query.get();
  assert.equal(row.value,ratio);assert.equal(row.bits,ratio===null?null:BigInt.asIntN(64,binary(ratio).bits));assert.equal(row.class,ratio===null?null:'finite');
  assert.throws(()=>db.exec("UPDATE din18599_element SET transparent_area_ratio_ieee754_bits=NULL,transparent_area_ratio_ieee754_class='finite' WHERE id=1"));db.close();
  assert.deepEqual(await restore(await importSqliteDatabase(readFileSync(file))),subject);
}}
finally {rmSync(work,{recursive:true,force:true})}
console.log('DIN18599 actual TypeScript SQLite projection, Node archive and restoration: absent, zero, 0.7, one passed');
const contract=JSON.parse(readFileSync(join(root,archive,'🧪️tests/🧫️fixtures/🎛️semantic.json'),'utf8'));
const extentWork=mkdtempSync(join(generated,'transparent-extent-'));
try {for(const expected of contract.cases){
  const subject=structuredClone(fixture);if(expected.id==='emptyCollections'){subject.zones=[];subject.elements=[]}
  const file=join(extentWork,expected.id);writeFileSync(file,await exportSqliteDatabase(await project(subject)));
  const db=new DatabaseSync(file);let rows=0,valueBytes=0,schemaBytes=0;const tableWidths={};
  const quote=x=>'"'+x.replaceAll('"','""')+'"';
  for(const table of db.prepare("SELECT name,sql FROM sqlite_schema WHERE type='table' ORDER BY name").all()){
    const name=quote(table.name);const columns=db.prepare('PRAGMA table_info('+name+')').all();tableWidths[table.name]=columns.length;
    schemaBytes+=Buffer.byteLength(table.name)+Buffer.byteLength(table.sql);rows+=db.prepare('SELECT count(*) n FROM '+name).get().n;
    for(const col of columns){const key=quote(col.name);valueBytes+=db.prepare("SELECT coalesce(sum(CASE typeof("+key+") WHEN 'null' THEN 0 WHEN 'integer' THEN 8 WHEN 'real' THEN 8 WHEN 'text' THEN length(CAST("+key+" AS BLOB)) WHEN 'blob' THEN length("+key+") END),0) n FROM "+name).get().n}
  }
  db.close();assert.equal(rows,expected.rows);assert.equal(valueBytes,expected.valueBytes);assert.equal(schemaBytes,contract.schemaBytes);assert.deepEqual(tableWidths,contract.tableWidths);
}}
finally {rmSync(extentWork,{recursive:true,force:true})}
console.log('DIN18599 SQLite independent semantic extent matches full and empty fixture budgets');
for(const bits of [0x8000000000000000n,0x7ff8000000000123n]) {
  const subject=structuredClone(fixture);subject.elements[0].transparentAreaRatio={bits};
  const bytes=await exportSqliteDatabase(await project(subject));
  assert.deepEqual(await restore(await importSqliteDatabase(bytes)),subject);
}
console.log('DIN18599 SQLite preserves authored negative-zero and NaN payload bits');
const damagedWork=mkdtempSync(join(generated,'transparent-invalid-'));
try {
  const subject=structuredClone(fixture);subject.elements[0].transparentAreaRatio=binary(0.7);
  for(const sql of ["UPDATE din18599_element SET transparent_area_ratio=0.6 WHERE id=1", "UPDATE din18599_element SET transparent_area_ratio_ieee754_bits=NULL WHERE id=1"]) {
    const file=join(damagedWork,'damaged.sqlite');writeFileSync(file,await exportSqliteDatabase(await project(subject)));
    const db=new DatabaseSync(file);db.exec('PRAGMA ignore_check_constraints=ON');db.exec(sql);db.close();
    await assert.rejects(restore(await importSqliteDatabase(readFileSync(file))));
  }
} finally {rmSync(damagedWork,{recursive:true,force:true})}
console.log('DIN18599 SQLite restoration refuses mismatched and partial IEEE companions');
