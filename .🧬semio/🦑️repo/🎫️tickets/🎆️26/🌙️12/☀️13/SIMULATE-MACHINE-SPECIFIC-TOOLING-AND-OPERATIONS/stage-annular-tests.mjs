import fs from 'node:fs/promises';import {createPatch} from '/Users/ueli/Documents/semio/node_modules/diff/libesm/index.js';
const base='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/';let patches=[];
const rep=(s,a,b)=>{if(s.split(a).length!==2)throw Error('anchor: '+a);return s.replace(a,b)};async function edit(p,f){let s=await fs.readFile(base+p,'utf8');patches.push(createPatch(p,s,f(s)));}
await edit('🧪️tests/🧫️fixtures/🔣️.json',s=>rep(s,'    "process3_measure_band_saw_curve": 35','    "process3_measure_band_saw_curve": 35,\n    "process3_recipe_annular_drill": 6,\n    "process3_measure_annular_drill": 12'));
await edit('🧪️tests/🧫️fixtures/🚦️public/🔣️.json',s=>rep(s,'"domainTables": 55','"domainTables": 57'));
await edit('🧪️tests/🚦️public/🟦️.ts',s=>rep(s,'"domainTables":55','"domainTables":57'));
await edit('🧪️tests/🦀️.rs',s=>{s=rep(s,'assert_eq!(database.tables.len(), 55);','assert_eq!(database.tables.len(), 57);');let a='            ProcessMeasure::BandSawCurve { kerf';let i=s.indexOf(a);if(i<0)throw Error('exhaustive test');s=s.slice(0,i)+'            ProcessMeasure::AnnularDrill { outer_radius, wall_thickness, stroke_depth, .. } => { for value in [outer_radius,wall_thickness,stroke_depth] { assert_eq!(value.to_bits(),w); } }\n'+s.slice(i);a='#[test]\nfn sqlite_snapshot_process3d_tool_change_native_formats_round_trip()';i=s.indexOf(a);if(i<0)throw Error('native test');return s.slice(0,i)+`#[test]
fn sqlite_snapshot_process3d_annular_drill_native_formats_round_trip() {
    for word in words() { for material in [crate::snapshot::StockMaterial::Concrete,crate::snapshot::StockMaterial::MildSteel] {
        let mut expected=full(word);let f=f64::from_bits(word);
        expected.workshop.machines[0].capabilities[0].recipe=MeasureRecipe::AnnularDrill {diameter:"diameter".into(),wall_thickness:"wall".into(),stroke_depth:"stroke".into(),required_material:material};
        expected.step_payloads.push(ProcessStep {id:"annular".into(),label:String::new(),input:String::new(),enabled:true,origin:None,measure:ProcessMeasure::AnnularDrill {outer_radius:f,wall_thickness:f,stroke_depth:f,required_material:material,pose:pose(f)}});
        let text=Process3dSnapshot::parse_dsl(&expected.print_dsl()).unwrap();assert_full(&text,&expected,word);
        let binary=Process3dSnapshot::decode_pack(&expected.encode_pack_with(&store::PackEncodeOptions::default()).unwrap()).unwrap();assert_full(&binary,&expected,word);
    }}
}
`+s.slice(i)});
await edit('🧪️tests/🟦️.ts',s=>s+`
import annularFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/annular-drilling.json";
test("Process3d SQLite preserves annular tool, material and exact binary64 words",async()=>{
 const word=(value:number)=>{const data=new DataView(new ArrayBuffer(8));data.setFloat64(0,value);return{bits:data.getBigUint64(0)}};
 for(const material of ["concrete","mildSteel"] as const){
  const expected=full("0000000000000000"); expected.stockPayload.material=material;
  expected.workshop.machines[0]!.capabilities[0]!.recipe={recipe:"annularDrill",diameter:"diameter",wallThickness:"wall",strokeDepth:"stroke",requiredMaterial:material};
  expected.stepPayloads.push({id:"annular",input:expected.stockId,label:"Annular",enabled:true,origin:undefined,measure:{measure:"annularDrill",outerRadius:word(annularFixture.tool.outerRadius),wallThickness:word(annularFixture.tool.wallThickness),strokeDepth:word(annularFixture.tool.strokeDepth),requiredMaterial:material,pose:expected.stockPose}});
  const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
  const sqlite=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});expect(sqlite.query("SELECT required_material,outer_radius_ieee754_bits FROM process3_measure_annular_drill").get()).toEqual({required_material:material,outer_radius_ieee754_bits:BigInt.asIntN(64,word(annularFixture.tool.outerRadius).bits)});sqlite.run("UPDATE process3_measure_annular_drill SET required_material='timber'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.query("UPDATE process3_measure_annular_drill SET required_material=?").run(material);sqlite.run("UPDATE process3_recipe_annular_drill SET required_material='freshConcrete'");await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();sqlite.close();
 }
});
`);
await fs.writeFile(new URL('./annular-tests.patch',import.meta.url),patches.join(''));console.log('annular archive tests staged');
