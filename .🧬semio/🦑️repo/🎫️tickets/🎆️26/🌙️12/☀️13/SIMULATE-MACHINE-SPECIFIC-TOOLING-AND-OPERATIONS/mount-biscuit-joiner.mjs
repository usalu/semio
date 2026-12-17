import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { applyPatch, createPatch } from "diff";

const editor = (await import("./compose-biscuit-editor-replay.mjs")).plannedEdits;
const archive = (await import("./compose-biscuit-archive.mjs")).plannedEdits;
const contract = (await import("./compose-biscuit-contract.mjs")).plannedEdits;
const contractAfter = new Map(contract.map(([path,,after]) => [path,after]));
const combined = new Map(editor.map(([path,...values]) => [path,values]));
for (const [path, before, after] of archive) {
    if (!combined.has(path)) {
        combined.set(path,[before,after]);
        continue;
    }
    const [original, edited] = combined.get(path);
    assert.deepEqual(original,before,path);
    if (edited === after) continue;
    const shared = contractAfter.get(path) ?? before;
    assert.equal(typeof shared,"string",path);
    const joined = applyPatch(edited,createPatch(path,shared,after));
    assert.notEqual(joined,false,path);
    combined.set(path,[before,joined]);
}

const testPath = "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🟦️.ts";
const testBefore = await readFile(testPath,"utf8");
const testAfter = testBefore+"\nimport biscuitFixture from \"../../../../🧬️schema/💡️inferences/🧪️tests/🧫️cases/biscuit-joiner-crescent.json\";\n\ntest(\"Process3d SQLite keeps the signed Biscuit Joiner datum and exact wheel thickness\", async () => {\n    const binary = (value: number) => {\n        const view = new DataView(new ArrayBuffer(8));\n        view.setFloat64(0, value);\n        return {bits: view.getBigUint64(0)};\n    };\n    const source = full(\"0000000000000000\");\n    const {settings, datum, cases} = biscuitFixture;\n    const shift = cases.find(sample => sample.id === \"translated\")!.shift!;\n    const moved = datum.map((value, axis) => value + shift[axis]!);\n    source.workshop.machines[0]!.capabilities[0]!.recipe = snapshot.parseProcess3dMeasureRecipe({\n        recipe: \"biscuitJoinerSlot\", ...Object.fromEntries(Object.keys(settings).map(field => [field, field])),\n    });\n    source.stepPayloads.push({\n        id: \"biscuit\", input: source.stockId, label: \"Biscuit\", enabled: true, origin: undefined,\n        measure: snapshot.parseProcess3dMeasure({\n            measure: \"biscuitJoinerSlot\", ...Object.fromEntries(Object.entries(settings).map(([field, value]) => [field, binary(value)])),\n            datum: moved.map(binary),\n        }),\n    });\n    const database = await snapshotSqlite0.process3dSnapshotToSqliteDatabase(source);\n    expect(await snapshotSqlite0.process3dSnapshotFromSqliteDatabase(database)).toEqual(source);\n    const sqlite = Database.deserialize(await exportSqliteDatabase(database), {safeIntegers: true});\n    try {\n        expect(sqlite.query(\"SELECT thickness_ieee754_bits, datum_1_ieee754_bits FROM process3_measure_biscuit_joiner_slot\").get()).toEqual({\n            thickness_ieee754_bits: BigInt.asIntN(64, binary(settings.thickness).bits),\n            datum_1_ieee754_bits: BigInt.asIntN(64, binary(moved[1]!).bits),\n        });\n        expect(sqlite.query(\"SELECT count(*) AS n FROM process3_measure_pose WHERE measure_id=(SELECT id FROM process3_measure WHERE variant='biscuitJoinerSlot')\").get()).toEqual({n: 0n});\n        expect(sqlite.query(\"PRAGMA foreign_key_check\").all()).toEqual([]);\n    } finally { sqlite.close(); }\n});\n";
new Bun.Transpiler({loader:"ts"}).transformSync(testAfter);
assert(!combined.has(testPath));
combined.set(testPath,[testBefore,testAfter]);

const read = path => readFile(path).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return null;
});
function verify(path, before, current) {
    assert(resolve(path).length <= 256,path);
    if (before === null) assert.equal(current,null,path);
    else assert(current?.equals(Buffer.from(before)),path + " changed. Rebase before writing.");
}

const rustfmt = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
for (const [path,[before,after]] of combined) {
    verify(path,before,await read(path));
    if (!path.endsWith(".rs")) continue;
    const run = Bun.spawnSync([rustfmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{
        stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"
    });
    assert.equal(run.exitCode,0,path+" "+run.stderr.toString());
}
const mount = Bun.argv.includes("--mount");
if (mount) {
    for (const [path,[before,after]] of combined) {
        verify(path,before,await read(path));
        if (before === null) await mkdir(dirname(path),{recursive:true});
        await writeFile(path,after,before === null ? {flag:"wx"} : undefined);
    }
}
export const plannedEdits = Array.from(combined,([path,[before,after]]) => [path,before,after]);
console.log((mount ? "Mounted " : "Verified ")+combined.size+" complete Biscuit Joiner paths.");
