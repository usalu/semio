/** 🔎 Checks discovery and the receipt guard without launching the application. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const here = dirname(fileURLToPath(import.meta.url));
const script = join(here, "structure-protection-journey.ts");
const list = spawnSync(process.execPath, ["--experimental-strip-types", script, "--list"], {encoding: "utf8"});
assert.equal(list.status, 0, list.stderr);
assert.deepEqual(list.stdout.trim().split("\n"), ["fixture", "add", "rename", "move", "remove", "export"]);
const unpinned = spawnSync(process.execPath, ["--experimental-strip-types", script], {encoding: "utf8"});
assert.notEqual(unpinned.status, 0); assert.match(unpinned.stderr, /provide --receipt-sha256/);
const mixed = spawnSync(process.execPath, ["--experimental-strip-types", script, "--list", "en"], {encoding: "utf8"});
assert.notEqual(mixed.status, 0); assert.match(mixed.stderr, /--list cannot be combined/);
const duplicate = spawnSync(process.execPath, ["--experimental-strip-types", script, "en", "en", `--receipt-sha256=${"a".repeat(64)}`], {encoding: "utf8"});
assert.notEqual(duplicate.status, 0); assert.match(duplicate.stderr, /duplicate locale/);
console.log("structure protection discovery and receipt guard: pass");
