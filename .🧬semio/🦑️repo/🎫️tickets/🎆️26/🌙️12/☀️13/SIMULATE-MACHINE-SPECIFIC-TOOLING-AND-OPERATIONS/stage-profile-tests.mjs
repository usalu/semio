import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_annular_drill": 12','    "process3_measure_annular_drill": 12,\n    "process3_recipe_through_profile": 10,\n    "process3_measure_through_profile": 34'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 57','"domainTables": 59'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":57','"domainTables":59'));
await edit('🧪️tests/🦀️.rs',s=>{s=rep(s,'assert_eq!(database.tables.len(), 57);','assert_eq!(database.tables.len(), 59);');let a='            ProcessMeasure::AnnularDrill { outer_radius';let i=s.indexOf(a);if(i<0)throw Error('exhaustive');s=s.slice(0,i)+'            ProcessMeasure::ThroughProfile { kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length,path,.. } => { for value in [kerf,nozzle_diameter,standoff,max_standoff,max_thickness,max_length].into_iter().chain(path.iter().flatten()) { assert_eq!(value.to_bits(),w); } }\n'+s.slice(i);return s;});
await edit('🧪️tests/🟦️.ts',s=>s+`
import profileFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/through-profile-line.json";
test("Process3d SQLite preserves all through-profile processes and exact settings",async()=>{
 const word=(v:number)=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,v);return{bits:d.getBigUint64(0)}};const op=profileFixture.operation;
 for(const process of ["plasma","fiberLaser","oxyFuel","abrasiveWaterjet"] as const){
  const expected=full("0000000000000000");expected.workshop.machines[0]!.capabilities[0]!.recipe={recipe:"throughProfile",process,edgeStart:true,kerf:"kerf",nozzleDiameter:"nozzle",standoff:"standoff",maxStandoff:"maxStandoff",maxThickness:"maxThickness",maxLength:"maxLength"};
  expected.stepPayloads.push({id:"profile",input:expected.stockId,label:"Profile",enabled:true,origin:undefined,measure:{measure:"throughProfile",process,edgeStart:true,kerf:word(op.kerf),nozzleDiameter:word(op.nozzleDiameter),standoff:word(op.standoff),maxStandoff:word(op.maxStandoff),maxThickness:word(op.maxThickness),maxLength:word(op.maxLength),path:[[word(0),word(0)],[word(op.end[0]!-op.start[0]!),word(op.end[1]!-op.start[1]!)]],pose:{...expected.stockPose,position:[word(op.start[0]!),word(op.start[1]!),word(op.start[2]!) ]}}});
  const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
  const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT process,edge_start,max_length_ieee754_bits FROM process3_measure_through_profile").get()).toEqual({process,edge_start:1n,max_length_ieee754_bits:BigInt.asIntN(64,word(op.maxLength).bits)});
  sqlite.run("UPDATE process3_measure_through_profile SET edge_start=2");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.query("UPDATE process3_measure_through_profile SET edge_start=1").run();sqlite.run("UPDATE process3_recipe_through_profile SET process='unknown'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.close();
 }
});
`);
await fs.writeFile(new URL('./profile-tests.patch',import.meta.url),patches.join(''));console.log('profile archive tests staged');
