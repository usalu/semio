import assert from 'node:assert/strict';
const p='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts',before=globalThis.rotaryHammerPrefix?.get(p)??await Bun.file(p).text();
const law=`
import hammerFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/rotary-hammer-anchor-hole.json";
test("Process3d SQLite preserves Rotary hammer workholding and exact words", async () => {
    const source=full("0000000000000000"),tool={...hammerFixture.cut,...hammerFixture.machine},hold=hammerFixture.fixture;
    const capability=source.workshop.machines[0]!.capabilities[0]!;
    capability.recipe=snapshot.parseProcess3dMeasureRecipe({recipe:"rotaryHammerAnchorBore",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?[field+"X",field+"Y",field+"Z"]:field]))});
    for(const [i,dustExtractionConfirmed] of [false,true].entries()){
        const measure=snapshot.parseProcess3dMeasure({measure:"rotaryHammerAnchorBore",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?value.map(machineWord):machineWord(value)])),datum:hammerFixture.datum.map(machineWord),tableMin:hold.table[0]!.map(machineWord),tableMax:hold.table[1]!.map(machineWord),clampMin:hold.clamp[0]!.map(machineWord),clampMax:hold.clamp[1]!.map(machineWord),dustExtractionConfirmed});
        source.stepPayloads.push({id:"rotary-hammer-"+i,input:source.stockId,label:"Rotary hammer",enabled:true,origin:undefined,measure});
    }
    const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(source);
    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(source);
    const physical=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});
    try {
        expect(physical.query("SELECT dust_extraction_confirmed FROM process3_measure_rotary_hammer_anchor_bore ORDER BY id").all()).toEqual([{dust_extraction_confirmed:0n},{dust_extraction_confirmed:1n}]);
        expect(physical.query("SELECT table_min_2_ieee754_bits,clamp_min_0_ieee754_bits FROM process3_measure_rotary_hammer_anchor_bore LIMIT 1").get()).toEqual({table_min_2_ieee754_bits:BigInt.asIntN(64,machineWord(hold.table[0]![2]!).bits),clamp_min_0_ieee754_bits:BigInt.asIntN(64,machineWord(hold.clamp[0]![0]!).bits)});
        expect(physical.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id IN (SELECT id FROM process3_measure WHERE variant=?)").get("rotaryHammerAnchorBore")).toEqual({n:0n});
        expect(physical.query("PRAGMA foreign_key_check").all()).toEqual([]);
        physical.run("UPDATE process3_measure_rotary_hammer_anchor_bore SET dust_extraction_confirmed=2");
        await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(physical.serialize()))).rejects.toThrow("dust extraction witness");
    } finally {physical.close();}
});
`;
assert(!before.includes('Process3d SQLite preserves Rotary hammer workholding'));export const plannedEdits=[[p,before,before+law]];console.log('Rotary hammer persistent SQLite regression staged.');
