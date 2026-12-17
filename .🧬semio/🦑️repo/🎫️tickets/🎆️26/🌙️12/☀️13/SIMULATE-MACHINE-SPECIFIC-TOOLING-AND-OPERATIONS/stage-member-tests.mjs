import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_through_profile": 34','    "process3_measure_through_profile": 34,\n    "process3_measure_place_member": 12'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 59','"domainTables": 60'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":59','"domainTables":60'));
await edit('🧪️tests/🦀️.rs',s=>{s=rep(s,'assert_eq!(database.tables.len(), 59);','assert_eq!(database.tables.len(), 60);');let a='            ProcessMeasure::ThroughProfile { kerf';let i=s.indexOf(a);if(i<0)throw Error('exhaustive test');return s.slice(0,i)+'            ProcessMeasure::PlaceMember {width,depth,height,..} => {for value in [width,depth,height] {assert_eq!(value.to_bits(),w);}}\n'+s.slice(i)});
await edit('🧪️tests/🟦️.ts',s=>s+`
import memberFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/member-placement.json";
test("Process3d SQLite preserves separately placed member and material",async()=>{
 const word=(v:number)=>{const d=new DataView(new ArrayBuffer(8));d.setFloat64(0,v);return{bits:d.getBigUint64(0)}};
 for(const material of ["mildSteel"] as const){
  const [width,depth,height]=memberFixture.dimensions;const [x,y,z]=memberFixture.cases[0]!.origin;
  const expected=full("0000000000000000");expected.stockPayload.material=material;expected.stepPayloads.push({id:"member",input:expected.stockId,label:"Member",enabled:true,origin:undefined,measure:{measure:"placeMember",width:word(width!),depth:word(depth!),height:word(height!),material,pose:{...expected.stockPose,position:[word(x!),word(y!),word(z!)]}}});
  const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
  const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT material,height_ieee754_bits FROM process3_measure_place_member").get()).toEqual({material,height_ieee754_bits:BigInt.asIntN(64,word(height!).bits)});sqlite.run("UPDATE process3_measure_place_member SET material='unknown'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.close();
 }
});
`);
await fs.writeFile(new URL('./member-tests.patch',import.meta.url),patches.join(''));console.log('member archive tests staged');
