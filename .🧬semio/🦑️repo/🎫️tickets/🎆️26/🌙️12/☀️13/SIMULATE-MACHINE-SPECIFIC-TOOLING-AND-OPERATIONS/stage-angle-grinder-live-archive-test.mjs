import assert from 'node:assert/strict';const p='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts',before=await Bun.file(p).text();assert(!before.includes('grinderFixture'));
const test=`
import grinderFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/angle-grinder-parting.json";

test("Process3d SQLite keeps grinder clamp, rig and exact authored feed", async () => {
    const sample=grinderFixture.cases[0]!,tool=sample.tool;
    const toWord=(value:number)=>{const bytes=new DataView(new ArrayBuffer(8));bytes.setFloat64(0,value);return {bits:bytes.getBigUint64(0)};};
    const measure=snapshot.parseProcess3dMeasure({measure:"angleGrinderParting",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?value.map(toWord):toWord(value)])),station:toWord(sample.station),feed:sample.feed.map(toWord)});
    const source=full("0000000000000000");source.workshop.machines[0]!.capabilities[0]!.recipe=snapshot.parseProcess3dMeasureRecipe({recipe:"angleGrinderParting",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?["X","Y","Z"].map(axis=>field+axis):field]))});
    source.stepPayloads.push({id:"grinder",input:"stock",label:"Grinder",enabled:true,origin:undefined,measure});const projected=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(source);expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(projected)).toEqual(source);
    const sqlite=Database.deserialize(await exportSqliteDatabase(projected),{safeIntegers:true});try {expect(sqlite.query("SELECT clamp_length_ieee754_bits, body_offset_1_ieee754_bits, feed_0_ieee754_bits FROM process3_measure_angle_grinder_parting").get()).toEqual({clamp_length_ieee754_bits:BigInt.asIntN(64,toWord(tool.clampLength).bits),body_offset_1_ieee754_bits:BigInt.asIntN(64,toWord(tool.bodyOffset[1]!).bits),feed_0_ieee754_bits:BigInt.asIntN(64,toWord(sample.feed[0]!).bits)});expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);}finally{sqlite.close();}
});
`;
const after=before+test;new Bun.Transpiler({loader:'ts'}).transformSync(after);export const plannedEdits=[[p,before,after]];console.log('Live Grinder SQLite semantic and exact-word regression staged.');
