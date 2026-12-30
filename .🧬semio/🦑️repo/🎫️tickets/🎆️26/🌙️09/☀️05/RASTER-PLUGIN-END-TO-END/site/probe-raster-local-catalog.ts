/** 📂️ Runs the Recent Documents browser gate on a selected packed site. */
import assert from "node:assert/strict";
import { verifyRasterScenarios } from "./raster-release-browser.ts";
assert.equal(process.argv.length, 3, "Pass the exact packed Raster site directory");
await verifyRasterScenarios(process.argv[2]!, /^Recent Documents after reload$/u, 1);
