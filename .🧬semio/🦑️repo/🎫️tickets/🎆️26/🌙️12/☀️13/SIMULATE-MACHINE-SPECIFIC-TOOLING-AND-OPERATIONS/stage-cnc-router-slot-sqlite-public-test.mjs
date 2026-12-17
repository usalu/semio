import assert from 'node:assert/strict';
const p='✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts',before=globalThis.cncRouterSlotPrefix?.get(p)??await Bun.file(p).text();
const law=`
import cncSlotFixture from "../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/cnc-router-slot-route.json";
test("Process3d SQLite preserves CNC slot workholding and exact words", async () => {
    const source=full("0000000000000000"),tool={...cncSlotFixture.cut,...cncSlotFixture.machine},hold=cncSlotFixture.support;
    const capability=source.workshop.machines[0]!.capabilities[0]!;
    capability.recipe=snapshot.parseProcess3dMeasureRecipe({recipe:"cncRouterSlotRoute",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?[field+"X",field+"Y",field+"Z"]:field]))});
    for(const [i,vacuumConfirmed] of [false,true].entries()){
        const measure=snapshot.parseProcess3dMeasure({measure:"cncRouterSlotRoute",...Object.fromEntries(Object.entries(tool).map(([field,value])=>[field,Array.isArray(value)?value.map(machineWord):machineWord(value)])),datum:cncSlotFixture.datum.map(machineWord),bedMin:hold.bed[0]!.map(machineWord),bedMax:hold.bed[1]!.map(machineWord),cupOne:hold.cups[0]!.map(machineWord),cupTwo:hold.cups[1]!.map(machineWord),cupThree:hold.cups[2]!.map(machineWord),vacuumConfirmed});
        source.stepPayloads.push({id:"cnc-slot-"+i,input:source.stockId,label:"CNC slot",enabled:true,origin:undefined,measure});
    }
    const database=await snapshotSqlite0.process3dSnapshotToSqliteDatabase(source);
    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(source);
    const physical=Database.deserialize(await exportSqliteDatabase(database),{safeIntegers:true});
    try {
        expect(physical.query("SELECT vacuum_confirmed FROM process3_measure_cnc_router_slot_route ORDER BY id").all()).toEqual([{vacuum_confirmed:0n},{vacuum_confirmed:1n}]);
        expect(physical.query("SELECT bed_min_2_ieee754_bits,cup_one_0_ieee754_bits FROM process3_measure_cnc_router_slot_route LIMIT 1").get()).toEqual({bed_min_2_ieee754_bits:BigInt.asIntN(64,machineWord(hold.bed[0]![2]!).bits),cup_one_0_ieee754_bits:BigInt.asIntN(64,machineWord(hold.cups[0]![0]!).bits)});
        expect(physical.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id IN (SELECT id FROM process3_measure WHERE variant=?)").get("cncRouterSlotRoute")).toEqual({n:0n});
        expect(physical.query("PRAGMA foreign_key_check").all()).toEqual([]);
        physical.run("UPDATE process3_measure_cnc_router_slot_route SET vacuum_confirmed=2");
        await expect(snapshotSqlite0.process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(physical.serialize()))).rejects.toThrow("vacuum confirmation");
    } finally {physical.close();}
});
`;
assert(!before.includes('Process3d SQLite preserves CNC slot workholding'));export const plannedEdits=[[p,before,before+law]];console.log('CNC slot persistent SQLite regression staged.');
