/** 🔎 Checks the standalone matrix discovery and receipt guard. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
const script = join(dirname(fileURLToPath(import.meta.url)), "profile-smoke-journey.ts");
const list = spawnSync(process.execPath, ["--experimental-strip-types", script, "--list"], {encoding: "utf8"});
assert.equal(list.status, 0, list.stderr); assert.deepEqual(list.stdout.trim().split("\n"), ["input", "editor-import", "editor-order", "edit", "export", "viewer-order", "viewer-grid"]);
const unpinned = spawnSync(process.execPath, ["--experimental-strip-types", script], {encoding: "utf8"});
assert.notEqual(unpinned.status, 0); assert.match(unpinned.stderr, /provide --receipt-sha256/);
console.log("profile smoke discovery and receipt guard: pass");
