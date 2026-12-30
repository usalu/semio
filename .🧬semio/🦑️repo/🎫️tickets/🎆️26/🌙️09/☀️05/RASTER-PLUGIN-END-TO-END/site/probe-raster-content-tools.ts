/** 🎮️ Runs the standalone packed Shape and Text acceptance case. */
import assert from "node:assert/strict";
import { verifyRasterScenarios } from "./raster-release-browser.ts";
assert.equal(process.argv.length, 3, "Pass the checked Raster site folder");
await verifyRasterScenarios(process.argv[2]!, /^Shape and Text editing$/u, 1);
