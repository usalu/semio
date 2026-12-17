import assert from 'node:assert/strict';
const p='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts',before=globalThis.floorSawPrefix?.get(p)??await Bun.file(p).text();
const test=`
import floorSawFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/floor-saw-crosscut.json";
test("Process3d SQLite preserves floor saw support and installed settings", async () => {
    const source=full("0000000000000000"),{supportLeft,supportRight,...tool}=floorSawFixture.machine;
    const capability=source.workshop.machines[0]!.capabilities[0]!;
    capability.recipe=snapshot.parseProcess3dMeasureRecipe({recipe:"floorSawCrosscut",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?[field+"X",field+"Y",field+"Z"]:field]))});
    const measure=snapshot.parseProcess3dMeasure({measure:"floorSawCrosscut",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?value.map(machineWord):machineWord(value)])),datum:floorSawFixture.datum.map(machineWord),supportLeftMin:supportLeft[0]!.map(machineWord),supportLeftMax:supportLeft[1]!.map(machineWord),supportRightMin:supportRight[0]!.map(machineWord),supportRightMax:supportRight[1]!.map(machineWord)});
    source.stepPayloads.push({id:"floor-saw",input:source.stockId,label:"Floor saw",enabled:true,origin:undefined,measure});
    const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(source);
    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(source);
    const physical=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});
    try {
        expect(physical.query("SELECT support_left_min_0_ieee754_bits, motor_offset_1_ieee754_bits FROM process3_measure_floor_saw_crosscut").get()).toEqual({support_left_min_0_ieee754_bits:BigInt.asIntN(64,machineWord(supportLeft[0]![0]!).bits),motor_offset_1_ieee754_bits:BigInt.asIntN(64,machineWord(tool.motorOffset[1]!).bits)});
        expect(physical.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id=(SELECT id FROM process3_measure WHERE variant=?)").get("floorSawCrosscut")).toEqual({n:0n});
        expect(physical.query("PRAGMA foreign_key_check").all()).toEqual([]);
    } finally {physical.close();}
});
`;
assert(!before.includes('Process3d SQLite preserves floor saw support'));export const plannedEdits=[[p,before,before+test]];console.log('Floor saw persistent SQLite regression staged.');
