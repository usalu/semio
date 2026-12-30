import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { releaseDiskReady } from "./release-disk.cjs";

test("the release follows the reported disk enforcement level before taking a memory grant", () => {
    const cases = JSON.parse(readFileSync(new URL("./release-disk.cases.json", import.meta.url), "utf8"));
    for (const { disk, canSubmit } of cases) assert.equal(releaseDiskReady(disk), canSubmit, JSON.stringify(disk));
});
