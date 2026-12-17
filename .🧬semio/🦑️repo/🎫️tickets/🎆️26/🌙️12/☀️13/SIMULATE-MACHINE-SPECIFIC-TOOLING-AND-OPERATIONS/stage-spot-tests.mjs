import fs from 'node:fs/promises';import {applyPatch,createPatch,parsePatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const root='/Users/ueli/Documents/semio/';const base='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';const pre=new Map();
let patches=[];const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let name=base+p,s=pre.get(name)??await fs.readFile(root+name,'utf8');patches.push(createPatch(name,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_place_member": 12','    "process3_measure_place_member": 12,\n    "process3_measure_spot_weld": 24,\n    "process3_recipe_spot_weld": 9'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 60','"domainTables": 62'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":60','"domainTables":62'));
await edit('🧪️tests/🦀️.rs',s=>{s=rep(s,'assert_eq!(database.tables.len(), 60);','assert_eq!(database.tables.len(), 62);');let a='            ProcessMeasure::PlaceMember {width';let i=s.indexOf(a);if(i<0)throw Error('test match');return s.slice(0,i)+'            ProcessMeasure::SpotWeld {electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach,..} => {for value in [electrode_radius,nugget_radius,lower_penetration,upper_penetration,stroke,max_stack,throat_reach] {assert_eq!(value.to_bits(),w);}}\n'+s.slice(i)});
await edit('🧪️tests/🟦️.ts',s=>s+`
import spotFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/spot-weld-contact.json";
test("Process3d SQLite preserves spot weld two inputs and exact tool settings",async()=>{
 const word=(v:number)=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,v);return{bits:d.getBigUint64(0)}};const op=spotFixture.tool;
 const expected=full("0000000000000000");expected.stockPayload.material="mildSteel";
 expected.workshop.machines[0]!.capabilities[0]!.recipe={recipe:"spotWeld",electrodeRadius:"electrode",nuggetRadius:"nugget",lowerPenetration:"lower",upperPenetration:"upper",stroke:"stroke",maxStack:"stack",throatReach:"throat"};
 expected.stepPayloads.push({id:"weld",input:spotFixture.upper.id,label:"Weld",enabled:true,origin:undefined,measure:{measure:"spotWeld",lowerInput:spotFixture.lower.id,electrodeRadius:word(op.electrodeRadius),nuggetRadius:word(op.nuggetRadius),lowerPenetration:word(op.lowerPenetration),upperPenetration:word(op.upperPenetration),stroke:word(op.stroke),maxStack:word(op.maxStack),throatReach:word(op.throatReach),pose:{...expected.stockPose,position:[word(op.entry[0]!),word(op.entry[1]!),word(op.entry[2]!) ]}}});
 const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
 const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT lower_input,nugget_radius_ieee754_bits FROM process3_measure_spot_weld").get()).toEqual({lower_input:spotFixture.lower.id,nugget_radius_ieee754_bits:BigInt.asIntN(64,word(op.nuggetRadius).bits)});expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);sqlite.close();
});
`);
await fs.writeFile(new URL('./spot-tests.patch',import.meta.url),patches.join(''));console.log('spot archive tests staged atop member overlay');
