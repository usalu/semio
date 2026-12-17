import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { binary64 } from "@semio-tech/framework/value/ieee754";
import { exportSqliteDatabase } from "@semio-tech/framework/io/sqlite-snapshot";
import { plannedEdits as wire } from "./stage-pocket-hole-jig-wire.mjs";
import { plannedEdits as sqlite } from "./stage-pocket-hole-jig-sqlite.mjs";

const entries = new Map([...wire, ...sqlite].filter(([path]) => /\.(ts|sql)$/.test(path))
    .map(([path, , file]) => [resolve(path), file]));
Bun.plugin({name: "staged-pocket-jig-archive", setup(builder) {
    builder.onResolve({filter: /^(?:\.{1,2}\/|\/)/}, args => {
        const path = resolve(dirname(args.importer || resolve("entry.ts")), args.path);
        if (entries.has(path)) return {path};
    });
    builder.onLoad({filter: new RegExp("^(" + [...entries.keys()].map(RegExp.escape).join("|") + ")$")}, args => {
        const staged = entries.get(args.path)!;
        if (args.path.endsWith(".sql")) return {contents: "export default " + JSON.stringify(staged), loader: "js"};
        return {contents: staged.replace(/with\s*\{\s*type\s*:\s*"text"\s*\}/g, ""), loader: "ts"};
    });
}});
const archive = resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/");
const { process3dSnapshotToSqliteDatabase, process3dSnapshotFromSqliteDatabase } = await import(pathToFileURL(resolve(archive, "🟦️.ts")).href);
const { process3dSqliteFixture } = await import(pathToFileURL(resolve(archive, "🧪️tests/🧰️support/🟦️.ts")).href);
const fixture = await Bun.file(new URL("./pocket-hole-jig.json", import.meta.url)).json();
const bindings = {pocketRadius: "bitRadius", stopDepth: "boreDepth"};

test("Pocket jig archive preserves installed settings and translated top datum without a pose", async () => {
    const nominal = fixture.cases.find(row => row.id === "nominal");
    const translated = fixture.cases.find(row => row.id === "translated");
    const expected = process3dSqliteFixture("0000000000000000");
    expected.workshop.machines[0].capabilities[0].recipe = {recipe: "pocketJigDrill",
        ...Object.fromEntries(Object.keys(nominal.tool).map(field => [field, bindings[field] ?? field]))};
    const measure = {measure: "pocketJigDrill",
        ...Object.fromEntries(Object.entries(nominal.tool).map(([field, value]) => [field, binary64(value)])),
        entry: translated.entry.map(binary64)};
    expected.stepPayloads.push({id: "pocket-jig", input: "stock", label: "Pocket Jig", enabled: true, origin: undefined, measure});
    const result = await process3dSnapshotToSqliteDatabase(expected);
    expect(await process3dSnapshotFromSqliteDatabase(result)).toEqual(expected);
    const db = Database.deserialize(await exportSqliteDatabase(result), {safeIntegers: true});
    try {
        expect(db.query("SELECT entry_1_ieee754_bits FROM process3_measure_pocket_jig_drill").get())
            .toEqual({entry_1_ieee754_bits: BigInt.asIntN(64, measure.entry[1].bits)});
        expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
    } finally {db.close();}
});
