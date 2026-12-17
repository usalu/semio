import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {pinnedPartitionCapacityV1, readPartitionReceiptBytesV1} from "../📌️receipt/🟦️.ts";
import fixture from "./receipt-read.json";

for(const row of fixture){
    test.if(row.type !== "link" || process.platform !== "win32")(row.id, () => {
        const directory = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "budget-receipt-"));
        const path = join(directory, "image.json");
        try {
            const json = JSON.stringify({maximumPhysicalBytes: row.value});
            if(row.type === "file") writeFileSync(path, json.padEnd(row.length ?? json.length, " "));
            if(row.type === "directory") mkdirSync(path);
            if(row.type === "link"){
                const other = join(directory, "other.json");
                writeFileSync(other, json);
                symlinkSync(other, path);
            }
            expect(readPartitionReceiptBytesV1(directory)).toBe(row.expected);
            expect(pinnedPartitionCapacityV1(directory, 96 * 2 ** 30)).toBe(typeof row.expected === "number" ? row.expected : 96 * 2 ** 30);
        } finally {
            rmSync(directory, {force:true, recursive:true});
        }
    });
}
