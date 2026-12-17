import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_through_profile": 34','    "process3_measure_through_profile": 34,\n    "process3_recipe_thread_tap": 8,\n    "process3_measure_thread_tap": 18'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 59','"domainTables": 61'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":59','"domainTables":61'));
await edit('🧪️tests/🦀️.rs',s=>{s=rep(s,'assert_eq!(database.tables.len(), 59);','assert_eq!(database.tables.len(), 61);');let a='            ProcessMeasure::ThroughProfile { kerf';let i=s.indexOf(a);if(i<0)throw Error('exhaustive test');return s.slice(0,i)+'            ProcessMeasure::ThreadTap { minor_radius,major_radius,pitch,stroke_depth,lead_length,.. } => { for value in [minor_radius,major_radius,pitch,stroke_depth,lead_length] { assert_eq!(value.to_bits(),w); } }\n'+s.slice(i)});
await edit('🧪️tests/🟦️.ts',s=>s+`
import tapFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/tap-engagement.json";
test("Process3d SQLite preserves tap dimensions and declared steel",async()=>{
 const word=(v:number)=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,v);return{bits:d.getBigUint64(0)}};const op=tapFixture.tap;const expected=full("0000000000000000");
 expected.stockPayload.material="mildSteel";expected.workshop.machines[0]!.capabilities[0]!.recipe={recipe:"threadTap",minorRadius:"minor",majorRadius:"major",pitch:"pitch",strokeDepth:"stroke",leadLength:"lead",requiredMaterial:"mildSteel"};
 expected.stepPayloads.push({id:"tap",input:expected.stockId,label:"Tap",enabled:true,origin:undefined,measure:{measure:"threadTap",minorRadius:word(op.minorRadius),majorRadius:word(op.majorRadius),pitch:word(op.pitch),strokeDepth:word(op.strokeDepth),leadLength:word(op.leadLength),requiredMaterial:"mildSteel",pose:{...expected.stockPose,position:[word(op.entry[0]!),word(op.entry[1]!),word(op.entry[2]!) ]}}});
 const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
 const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT required_material,pitch_ieee754_bits FROM process3_measure_thread_tap").get()).toEqual({required_material:"mildSteel",pitch_ieee754_bits:BigInt.asIntN(64,word(op.pitch).bits)});
 sqlite.run("UPDATE process3_measure_thread_tap SET required_material='concrete'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.run("UPDATE process3_measure_thread_tap SET required_material='mildSteel'");sqlite.run("UPDATE process3_recipe_thread_tap SET required_material='timber'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.close();
});
`);
await fs.writeFile(new URL('./tap-tests.patch',import.meta.url),patches.join(''));console.log('tap archive tests staged');
