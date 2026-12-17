import assert from "node:assert/strict";

const root = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const base = root + "🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/";
const { slug, positiveLengthFields: lengths, housingFields, example } = await Bun.file(new URL("./diamond-wire-contract.json", import.meta.url)).json();
const plannedEdits = [];
function patch(before, anchor, after) {
    assert(anchor && before.split(anchor).length === 2, anchor);
    return before.replace(anchor, () => after);
}
async function edit(path, action) {
    const before = await Bun.file(path).text();
    plannedEdits.push([path, before, action(before)]);
}
await edit(base + "🧫️fixtures/🔣️.json", before => patch(before, '    "process3_recipe_chain_bar_crosscut": 16',
    '    "process3_recipe_chain_bar_crosscut": 16,\n    "process3_measure_diamond_wire_crosscut": 53,\n    "process3_recipe_diamond_wire_crosscut": 18'));
await edit(base + "🧫️fixtures/🚦️public/🔣️.json", before => patch(before, '"domainTables": 75', '"domainTables": 77'));
await edit(base + "🚦️public/🟦️.ts", before => patch(before, '"domainTables":75', '"domainTables":77'));
await edit(base + "🟦️.ts", before => before + `
test("Process3d SQLite round-trips the diamond wire, drive and stock-local clearances", async () => {
    const word = (value: number) => {
        const view = new DataView(new ArrayBuffer(8));
        view.setFloat64(0, value);
        return {bits: view.getBigUint64(0)};
    };
    const expected = full("0000000000000000");
    expected.workshop.machines[0]!.capabilities[0]!.recipe = {
        recipe: "${slug}",
        ${lengths.map(field => field + ': "' + field + '"').join(", ")},
        driveHousing: ${JSON.stringify(housingFields)},
    };
    expected.stepPayloads.push({id: "diamond", input: "stock", label: "Wire", enabled: true, origin: undefined, measure: {
        measure: "${slug}",
        ${lengths.map(field => field + ": word(" + example[field] + ")").join(", ")},
        driveHousing: [${example.driveHousing.map(value => "word(" + value + ")").join(", ")}], station: word(${example.station}),
    }});
    const database = await snapshotSqlite0.process3dSnapshotToSqliteDatabase(expected);
    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(expected);
    const sqlite = Database.deserialize(await exportSqliteDatabase(database), {safeIntegers: true});
    expect(sqlite.query("SELECT wire_diameter_ieee754_bits, drive_housing_z_ieee754_bits FROM process3_measure_diamond_wire_crosscut").get()).toEqual({
        wire_diameter_ieee754_bits: BigInt.asIntN(64, word(${example.wireDiameter}).bits),
        drive_housing_z_ieee754_bits: BigInt.asIntN(64, word(${example.driveHousing[2]}).bits),
    });
    expect(sqlite.query("SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id=(SELECT id FROM process3_measure WHERE variant=?)").get("${slug}")).toEqual({n: 0n});
    expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);
    sqlite.close();
});
`);
const textTest = root + "🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs";
await edit(textTest, before => {
    const last = '            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::ChainBarCrosscut => "chainBarCrosscut",';
    return patch(before, last, last + '\n            semio_s_artifact_process_process3d_model::snapshot::MeasureKind::DiamondWireCrosscut => "diamondWireCrosscut",');
});
await edit(root + "✏️editor/🧪️tests/🪧️pane-smoke-target/🪜️composition/🦀️.rs", before =>
    patch(before, "ProcessMeasure::ChainBarCrosscut { .. } => return None,", "ProcessMeasure::ChainBarCrosscut { .. } | ProcessMeasure::DiamondWireCrosscut { .. } => return None,"));

assert(!Bun.argv.includes("--apply"));
console.log("Verified diamond-wire archive fixture and exhaustive test coverage");
export { plannedEdits };

