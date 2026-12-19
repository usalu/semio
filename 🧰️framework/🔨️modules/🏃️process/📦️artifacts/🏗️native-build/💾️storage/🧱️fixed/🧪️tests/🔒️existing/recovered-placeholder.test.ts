import {expect, test} from "bun:test";
import {existsSync, lstatSync, mkdirSync, mkdtempSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {loadProductFunctionsV1} from "../../../../../../🧪️testing/🧩️extracted-function/🟦️.ts";

/** 🩺️ A swap journal that recovery settles into a partition whose original placeholder is gone is reborn like any other lost placeholder, never refused with "Original underlying placeholder directory required". */
test("a recovered swap that leaves no original placeholder reports an unpublished partition", async () => {
    const parent = mkdtempSync(join(tmpdir(), "semio-recovered-")), directory = join(parent, "p");
    try {
        mkdirSync(join(directory, "m"), {recursive: true});
        writeFileSync(join(directory, "image.json"), "{}");
        let recovered = false;
        const calls: string[] = [];
        const {fixedPersistentState} = await loadProductFunctionsV1(new URL("../../🟦️.ts", import.meta.url), ["fixedPersistentState"], {
            checkResourceLeaseControl: () => {},
            existsSync, join, JSON, lstatSync,
            healNativeProcessBootV1: async () => {},
            nativePartitionPublicationPendingV1: () => false,
            requireNativeImagePublicationSettledV1: () => {},
            nativeDirectorySwapPendingV1: () => !recovered,
            recoverNativeDirectoryV1: () => {recovered = true; calls.push("recover");},
            nativeImageRootV1: (path: string) => join(path, "m"),
            nativeFixedPartitionVerdictV1: () => {calls.push("verdict"); return recovered ? "rebirth" : "open";},
            requirePublishedFixedBackingFileV1: () => {throw Error("Original underlying placeholder directory required");},
        });
        const options = {directory, leaseDirectory: join(parent, "l"), control: {}};
        expect(await fixedPersistentState(options, {filename: "fixed.dir"}, undefined, true, false)).toBe("unpublished");
        expect(calls).toEqual(["verdict", "recover", "verdict"]);
        expect(existsSync(directory)).toBe(true);
        calls.length = 0;
        expect(await fixedPersistentState(options, {filename: "fixed.dir"}, undefined, false, true)).toBe("unpublished");
        expect(calls).toEqual(["verdict"]);
    } finally {
        rmSync(parent, {recursive: true, force: true});
    }
});
