import assert from "node:assert/strict";
import { readFileSync, mkdtempSync, writeFileSync, rmSync } from "node:fs";
import { registerHooks } from "node:module";
import { join, resolve } from "node:path";
import { pathToFileURL, fileURLToPath } from "node:url";
import { DatabaseSync } from "node:sqlite";

const [root, ticket, ventilationRoot] = process.argv.slice(2).map(path => resolve(path));
const framework = resolve("🧰️framework/📦️packages/🟦️typescript");
const exports = JSON.parse(readFileSync(join(framework, "package.json"), "utf8")).exports;
const contract = resolve("✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🟦️.ts");

registerHooks({
    resolve(specifier, context, next) {
        if (specifier === "bun:sqlite")
            return { url: "data:text/javascript,export { DatabaseSync as Database } from 'node:sqlite'", shortCircuit: true };
        if (specifier === "@semio-tech/norm-js/registry/contract")
            return { url: pathToFileURL(contract).href, shortCircuit: true };
        if (specifier.startsWith("@semio-tech/framework/")) {
            const target = exports["." + specifier.slice("@semio-tech/framework".length)];
            if (typeof target === "string")
                return { url: pathToFileURL(join(framework, target)).href, shortCircuit: true };
        }
        return next(specifier, context);
    },
    load(url, context, next) {
        if (context.importAttributes?.type === "text") {
            const text = readFileSync(fileURLToPath(url), "utf8");
            return { format: "module", source: "export default " + JSON.stringify(text), shortCircuit: true };
        }
        return next(url, context);
    },
});

const fromFile = path => import(pathToFileURL(join(root, path)).href);
const readJson = path => JSON.parse(readFileSync(join(root, path), "utf8"));
const { parseEn1993Snapshot } = await fromFile("🧬️schema/📸️snapshot/🟦️.ts");
const { parseEn1993Diff } = await fromFile("🧬️schema/🔺️diff/🟦️.ts");
const { parseEn1993Mutation } = await fromFile("🧬️schema/🧬️mutations/🟦️.ts");
const archive = "🚪️io/🪶️sqlite/📸️snapshot";
const native = readJson(archive + "/🧪️tests/🧫️fixtures/🔣️.json").snapshot;
native.cases = [{ id: "cases-a", labelEn: "Plate", labelDe: "Platte", entryId: "C93-01", numbers: [{ id: "p_plate", value: 0.02 }], texts: [{ id: "report", value: "site" }] }];
const records = { removed: [], inserted: [{ index: 0, row: native.cases[0] }], moved: [], modified: [] };
const delta = readJson("🧪️tests/🧫️fixtures/🧬️mutations/🥶️change-cf-purlin-lateral-ratio/✅apply/🔣️.diff.json");
assert.deepEqual(parseEn1993Snapshot(native).cases, native.cases);
assert.deepEqual(parseEn1993Diff({ ...delta, cases: records }).cases, records);
for (const mutation of [
    { InsertCase: { index: 0, case: native.cases[0] } },
    { RemoveCase: { id: "cases-a" } },
    { ChangeCaseLabelEn: { caseId: "cases-a", newValue: "Case" } },
    { ChangeCaseLabelDe: { caseId: "cases-a", newValue: "Fall" } },
    { ChangeCaseEntryId: { caseId: "cases-a", newValue: "C93-31" } },
    { ChangeCaseNumber: { caseId: "cases-a", key: "p_plate", value: 0.02 } },
    { ChangeCaseText: { caseId: "cases-a", key: "route", value: "unknown" } },
]) {
    assert.deepEqual(parseEn1993Mutation(mutation), mutation);
}
assert.throws(() => parseEn1993Mutation({ ChangeCaseNumber: { caseId: "cases-a", key: "p_plate", value: "bad" } }));

const { ownIeee754Fixture } = await import("@semio-tech/framework/io/sqlite-snapshot/testing/semantic-extent");
const { exportSqliteDatabase, importSqliteDatabase } = await import("@semio-tech/framework/io/sqlite-snapshot");
const { en1993SnapshotToSqliteDatabase, en1993SnapshotFromSqliteDatabase } = await fromFile(archive + "/🟦️.ts");
const owned = ownIeee754Fixture(native, readJson("🧬️schema/📸️snapshot/🔣️.json"), 0x8000000000000000n);
const projected = await en1993SnapshotToSqliteDatabase(owned);
assert.deepEqual(await en1993SnapshotFromSqliteDatabase(projected), owned);

const temporary = mkdtempSync(join(ticket, "🗑️generated", "en1993-sqlite-"));
try {
    const file = join(temporary, "snapshot.sqlite");
    writeFileSync(file, await exportSqliteDatabase(projected));
    const sqlite = new DatabaseSync(file);
    try {
        assert.equal(sqlite.prepare("PRAGMA integrity_check").get().integrity_check, "ok");
        assert.deepEqual(sqlite.prepare("PRAGMA foreign_key_check").all(), []);
        sqlite.exec("UPDATE en1993_case_text SET value = 'SQLite evidence'");
    } finally {
        sqlite.close();
    }
    const updated = await en1993SnapshotFromSqliteDatabase(await importSqliteDatabase(readFileSync(file)));
    assert.equal(updated.cases[0].numbers[0].value.bits, 0x8000000000000000n);
    assert.equal(updated.cases[0].texts[0].value, "SQLite evidence");
} finally {
    rmSync(temporary, { recursive: true, force: true });
}
console.log("EN 1993 TypeScript snapshot, case diff, seven mutations and SQLite recreation passed.");

const ventilationFromFile = path => import(pathToFileURL(join(ventilationRoot, path)).href);
const ventilationJson = path => JSON.parse(readFileSync(join(ventilationRoot, path), "utf8"));
const ventilation = ventilationJson(archive + "/🧪️tests/🧫️fixtures/🔣️.json");
const airflow = {
    originalDocuments: "reviewed", subsequentAlterations: "noneKnown",
    originalDocumentsBasis: "Drawings", subsequentAlterationsBasis: "Site visit",
    designDocumentation: "", systemCharacteristics: "", operationsAndMaintenance: "",
    visualSurvey: "", inspectionReport: "", recommendations: "",
    supplyAirflowM3H: 1200.25, supplyAirflowReference: "Measured at AHU",
    extractAirflowM3H: 0, extractAirflowReference: "Calculated from outlets",
};
ventilation.ventSystems[0].inspectionEvidence = airflow;
const { parseDin16798Snapshot } = await ventilationFromFile("🧬️schema/📸️snapshot/🟦️.ts");
assert.deepEqual(parseDin16798Snapshot(ventilation).ventSystems[0].inspectionEvidence, airflow);
const ventilationOwned = ownIeee754Fixture(ventilation, ventilationJson("🧬️schema/📸️snapshot/🔣️.json"));
ventilationOwned.ventSystems[0].inspectionEvidence.extractAirflowM3H = { bits: 0x8000000000000000n };
const { din16798SnapshotToSqliteDatabase, din16798SnapshotFromSqliteDatabase } = await ventilationFromFile(archive + "/🟦️.ts");
const ventilationDb = await din16798SnapshotToSqliteDatabase(ventilationOwned);
assert.deepEqual(await din16798SnapshotFromSqliteDatabase(ventilationDb), ventilationOwned);
const airflowWork = mkdtempSync(join(ticket, "🗑️generated", "din16798-sqlite-"));
try {
    const file = join(airflowWork, "snapshot.sqlite");
    writeFileSync(file, await exportSqliteDatabase(ventilationDb));
    const engine = new DatabaseSync(file);
    try {
        assert.equal(engine.prepare("PRAGMA integrity_check").get().integrity_check, "ok");
        const words = engine.prepare("SELECT kind, value_ieee754_bits AS bits FROM din16798_inspection_airflow ORDER BY kind");
        words.setReadBigInts(true);
        assert.equal(words.get().bits, -9223372036854775808n);
        engine.exec("DELETE FROM din16798_inspection_airflow WHERE kind = 'extract'");
    } finally {
        engine.close();
    }
    const reopened = await din16798SnapshotFromSqliteDatabase(await importSqliteDatabase(readFileSync(file)));
    assert.equal(reopened.ventSystems[0].inspectionEvidence.extractAirflowM3H, null);
    assert.equal(reopened.ventSystems[0].inspectionEvidence.extractAirflowReference, "Calculated from outlets");
    assert.deepEqual(reopened.ventSystems[0].inspectionEvidence.supplyAirflowM3H, ventilationOwned.ventSystems[0].inspectionEvidence.supplyAirflowM3H);
} finally {
    rmSync(airflowWork, { recursive: true, force: true });
}
console.log("DIN EN 16798 TypeScript directional airflow and SQLite recreation passed.");
