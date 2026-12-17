import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};
async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_air_bend": 23','    "process3_measure_air_bend": 23,\n    "process3_recipe_band_saw_curve": 7,\n    "process3_measure_band_saw_curve": 35'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 53','"domainTables": 55'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":53','"domainTables":55'));
await edit('🧪️tests/🦀️.rs',s=>rep(s,'assert_eq!(database.tables.len(), 53);','assert_eq!(database.tables.len(), 55);'));
await edit('🧪️tests/🟦️.ts',s=>s+`
import bandFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/band-saw-curve.json";
test("Process3d SQLite preserves authored band saw contour words", async () => {
  const expected = full("0000000000000000");
  const word = (value: number) => { const data = new DataView(new ArrayBuffer(8)); data.setFloat64(0,value); return { bits:data.getBigUint64(0) }; };
  const [start,mid,end] = bandFixture.points as [[number,number],[number,number],[number,number]];
  const path: [[ReturnType<typeof word>,ReturnType<typeof word>],[ReturnType<typeof word>,ReturnType<typeof word>],[ReturnType<typeof word>,ReturnType<typeof word>]] = [[word(0),word(0)],[word(mid[0]-start[0]),word(mid[1]-start[1])],[word(end[0]-start[0]),word(end[1]-start[1])]];
  expected.stockPayload.material = "timber";
  expected.workshop.machines[0]!.capabilities[0]!.recipe = { recipe:"bandSawCurve",kerf:"kerf",bladeWidth:"bladeWidth",minimumRadius:"minimumRadius",throatDepth:"throatDepth",maxCutHeight:"maxCutHeight" };
  expected.stepPayloads.push({ id:"band",input:expected.stockId,label:"Curve",enabled:true,origin:undefined,measure:{measure:"bandSawCurve",kerf:word(bandFixture.blade.kerf),bladeWidth:word(bandFixture.blade.width),minimumRadius:word(bandFixture.blade.minimumRadius),throatDepth:word(bandFixture.blade.throat),maxCutHeight:word(bandFixture.blade.maxHeight),path,pose:{...expected.stockPose,position:[word(start[0]),word(start[1]),word(bandFixture.stock.max[2]!)]}}});
  const database = await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);
  expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
  const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});
  expect(sqlite.query("SELECT path1_x_ieee754_bits FROM process3_measure_band_saw_curve").get()).toEqual({path1_x_ieee754_bits:BigInt.asIntN(64,path[1][0].bits)});
  expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);sqlite.close();
});
`);
await fs.writeFile(new URL('./band-tests.patch',import.meta.url),patches.join(''));console.log('archive fixture tests staged');
