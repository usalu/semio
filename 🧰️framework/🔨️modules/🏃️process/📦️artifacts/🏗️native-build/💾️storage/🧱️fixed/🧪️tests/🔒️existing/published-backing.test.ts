import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";
import cases from "./published-backing.json" with {type:"json"};

test("fixed partition inspection distinguishes a cold birth from missing published backing", async () => {
    const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
    if (!artifacts) throw Error("Test artifact directory required");
    const scratch = mkdtempSync(join(artifacts, "fixed-state-"));
    const db = new Database(":memory:");
    try {
        const {fixedPersistentState, requirePublishedNativeDirectoryBackingV1} = await loadProductFunctionsV1(new URL("../../🟦️.ts", import.meta.url), ["fixedPersistentState", "requirePublishedNativeDirectoryBackingV1"], {
            checkResourceLeaseControl: () => {},
            existsSync, join, JSON, lstatSync,
            requireNativeImagePublicationSettledV1: () => {},
            nativePartitionPublicationPendingV1: () => false,
            nativeDirectorySwapPendingV1: () => false,
            nativeImageRootV1: (directory: string) => join(directory, "m"),
            readNativeImageRetirementFileV1: (path: string) => ({bytes: readFileSync(path)}),
        });
        const oracle = db.query("SELECT CASE WHEN NOT ?1 THEN 'absent' WHEN EXISTS (SELECT 1 FROM json_each(?2) WHERE value = 'image.json') THEN 'missing-backing' ELSE 'unpublished' END AS status");
        for (const [index, row] of cases.entries()) {
            const directory = join(scratch, String(index));
            if (row.directory) mkdirSync(directory);
            for (const name of row.members) {
                if (name === "m") {
                    mkdirSync(join(directory, name));
                    writeFileSync(join(directory, name, "keep"), "retained state");
                } else {
                    writeFileSync(join(directory, name), "{}");
                }
            }
            const expected = oracle.get(Number(row.directory), JSON.stringify(row.members)) as {status: string};
            expect(expected.status, row.name).toBe(row.status);
            const preflight = () => requirePublishedNativeDirectoryBackingV1(directory);
            if (row.status === "missing-backing") expect(preflight).toThrow("Published fixed partition backing is missing");
            else expect(preflight).not.toThrow();
            const observe = () => fixedPersistentState({directory, control: {}}, {filename: "fixed.dir"}, undefined, false, true);
            if (row.status === "missing-backing") await expect(observe()).rejects.toThrow("Published fixed partition backing is missing");
            else expect(await observe(), row.name).toBe(row.status);
            expect(existsSync(directory)).toBe(row.directory);
            if (row.directory) expect(readdirSync(directory).sort()).toEqual([...row.members].sort());
            if (row.members.includes("m")) expect(readFileSync(join(directory,"m","keep"),"utf8")).toBe("retained state");
        }
    } finally {
        db.close();
        rmSync(scratch, {recursive: true, force: true});
    }
});
