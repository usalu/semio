import { readFile, mkdir, writeFile, unlink } from 'node:fs/promises';
import { pathToFileURL } from 'node:url';
import { deepStrictEqual } from 'node:assert';
import { DatabaseSync } from 'node:sqlite';
import { binary64 } from '@semio-tech/framework/value/ieee754';
import { exportSqliteDatabase, importSqliteDatabase } from '@semio-tech/framework/io/sqlite-snapshot';

const base = '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot';
const owner = await import(pathToFileURL(`${process.cwd()}/${base}/🟦️.ts`));
const f = JSON.parse(await readFile(`${base}/🧪️tests/🧫️fixtures/🔣️.json`, 'utf8'));
const evidence = JSON.parse(await readFile(`${base}/🧪️tests/🧫️fixtures/🗂️inspection.json`, 'utf8'));
const floatFields = (row, fields) => Object.assign(row, Object.fromEntries(fields.map(key => [key, binary64(row[key])])));
const snapshot = floatFields({...f}, ['thetaRmC','outdoorCo2Ppm','envelopeN50HInv','envelopeVolumeM3','cellarAreaM2','cellarVentilationM3H','nightSetbackK']);
snapshot.zones = f.zones.map(z => floatFields({...z,unoccupiedVentilation:null,hourlyComfort:null,localThermalComfort:null}, ['floorAreaM2','tOpWinterC','tOpSummerC','airSpeedMS','clothingClo','metabolicRateMet','rhPercent','outdoorAirSuppliedM3H','co2Ppm','illuminanceLx','noiseDb','turbulenceIntensityPercent']));
snapshot.ventSystems = f.ventSystems.map(v => floatFields({...v,inspectionEvidence:null}, ['sfpWM3S','heatRecoveryEta','humidificationRequiredKgH','humidificationProvidedKgH','fanQVM3S','fanTRunH','ductTestPressurePa','ductLeakageM3SM2','designAirflowM3H']));
snapshot.ventSystems[0].inspectionEvidence = evidence;
const bytes = await exportSqliteDatabase(await owner.din16798SnapshotToSqliteDatabase(snapshot));
deepStrictEqual(await owner.din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(bytes)), snapshot);
const directory = '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS/🗑️generated';
const path = `${directory}/operating-period-check.sqlite`;
await mkdir(directory, { recursive: true });
try {
  await writeFile(path, bytes);
  const db = new DatabaseSync(path, { readOnly: true });
  try {
    const row = db.prepare('SELECT building_use_periods, control_operating_periods, operating_period_comparison FROM din16798_inspection_evidence').get();
    deepStrictEqual({...row}, {building_use_periods:evidence.buildingUsePeriods,control_operating_periods:evidence.controlOperatingPeriods,operating_period_comparison:evidence.operatingPeriodComparison});
  } finally { db.close(); }
} finally { await unlink(path); }
console.log('Live TypeScript SQLite export/import and independent SQLite query passed');
