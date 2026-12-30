/** 🔎 Checks rich-preview journey discovery and its receipt guard. */
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {dirname, join} from "node:path";
import {fileURLToPath} from "node:url";
const script = join(dirname(fileURLToPath(import.meta.url)), "viewer-rich-journey.ts");
const run = (...args) => spawnSync(process.execPath, ["--experimental-strip-types", script, ...args], {encoding: "utf8"});
const list = run("--list"); assert.equal(list.status, 0, list.stderr);
assert.deepEqual(list.stdout.trim().split("\n"), ["fixture", "viewer-import", "picture", "progressive-picture", "cached-chart", "uncached-fallback", "unsupported-chart", "marker-chart", "links", "external-link-open", "notes", "threads"]);
const unpinned = run(); assert.notEqual(unpinned.status, 0); assert.match(unpinned.stderr, /provide --receipt-sha256/);
const mixed = run("--list", "en"); assert.notEqual(mixed.status, 0); assert.match(mixed.stderr, /--list cannot be combined/);
const duplicate = run("en", "en", `--receipt-sha256=${"a".repeat(64)}`); assert.notEqual(duplicate.status, 0); assert.match(duplicate.stderr, /duplicate locale/);
console.log("viewer rich discovery and receipt guard: pass");
