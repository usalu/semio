import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve, dirname } from "node:path";
import { pathToFileURL } from "node:url";
import { binary64 } from "@semio-tech/framework/value/ieee754";
import { exportSqliteDatabase } from "@semio-tech/framework/io/sqlite-snapshot";
import { plannedEdits as wire } from "./stage-wall-saw-wire.mjs";
const prefix = new Map();
globalThis.pocketJigPrefix=prefix;
globalThis.wallSawPrefix=prefix;
const {plannedEdits:sqlite}=await import("./stage-wall-saw-sqlite.mjs");

const entries = new Map([...wire, ...sqlite].filter(([path]) => /\.(ts|sql)$/.test(path))
    .map(([path, , file]) => [resolve(path), file]));
Bun.plugin({name: "staged-wall-saw-archive", setup(builder) {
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
const fixture = await Bun.file(new URL("./wall-saw-panel.json", import.meta.url)).json();
const bindings = {};

test("Wall saw archive preserves tool and supports without a pose", async () => {
    const nominal = fixture.cases[0];
    const translated = fixture.cases[0];
    const expected = process3dSqliteFixture("0000000000000000");
    expected.workshop.machines[0].capabilities[0].recipe = {recipe: "wallSawPanel",
        ...Object.fromEntries(Object.keys(nominal.tool).map(field => [field, bindings[field] ?? field]))};
    const measure = {measure: "wallSawPanel",
        ...Object.fromEntries(Object.entries(nominal.tool).map(([field, value]) => [field, binary64(value)])),
        front:binary64(translated.front),station:binary64(translated.station),feed:translated.feed.map(binary64),rail:translated.rail.map(binary64),anchors:translated.anchors.map(binary64),leftSupportMin:translated.supports[0][0].map(binary64),leftSupportMax:translated.supports[0][1].map(binary64),rightSupportMin:translated.supports[1][0].map(binary64),rightSupportMax:translated.supports[1][1].map(binary64)};
    expected.stepPayloads.push({id: "wall-saw", input: "stock", label: "Wall Saw", enabled: true, origin: undefined, measure});
    const result = await process3dSnapshotToSqliteDatabase(expected);
    expect(await process3dSnapshotFromSqliteDatabase(result)).toEqual(expected);
    const db = Database.deserialize(await exportSqliteDatabase(result), {safeIntegers: true});
    try {
        expect(db.query("SELECT station_ieee754_bits FROM process3_measure_wall_saw_panel").get())
            .toEqual({station_ieee754_bits: BigInt.asIntN(64, measure.station.bits)});
        expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
    } finally {db.close();}
});
