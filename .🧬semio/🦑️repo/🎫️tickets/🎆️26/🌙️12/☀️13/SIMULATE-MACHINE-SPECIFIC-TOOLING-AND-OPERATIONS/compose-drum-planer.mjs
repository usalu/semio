import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { applyPatch, createPatch } from "diff";

const { plannedEdits: miter } = await import("./compose-sliding-miter.mjs");
const files = new Map(), original = new Map(), prefix = new Map();
for (const [path, before, after] of miter) {
    original.set(path, before);
    files.set(path, after);
    prefix.set(path, after);
}

globalThis.drumPlanerMiterPrefix = prefix;
const stages = ["wire", "records", "flow", "sqlite", "tests", "flow-tests", "replay", "catalog", "editor", "projections", "exhaustive", "mounted-test"];
for (const stage of stages) {
    const module = await import("./stage-drum-planer-" + stage + ".mjs");
    const edits = module.plannedEdits ?? module.plans;
    assert(Array.isArray(edits), stage + " must export its planned edits");
    for (const [path, before, after] of edits) {
        if (!original.has(path)) original.set(path, before);
        const current = files.has(path) ? files.get(path) : before;
        if (before === null) {
            assert.equal(current, null, path);
            files.set(path, after);
        } else if (Buffer.isBuffer(before)) {
            assert(Buffer.isBuffer(current) && current.equals(before), path);
            files.set(path, after);
        } else {
            const merged = current === before ? after : applyPatch(current, createPatch(path, before, after));
            assert.notEqual(merged, false, stage + " cannot merge " + path);
            files.set(path, merged);
        }
    }
}

for (const [path, file] of files) {
    const before = original.get(path);
    const current = await readFile(path).catch(error => {
        if (error.code !== "ENOENT") throw error;
        return null;
    });
    if (before === null) assert.equal(current, null, path);
    else assert(current?.equals(Buffer.from(before)), path + " changed since staging");
    if (path.endsWith(".rs")) {
        const format = Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(file), stdout: "ignore", stderr: "pipe"});
        assert.equal(format.exitCode, 0, path + "\n" + format.stderr.toString());
    }
}

assert(!Bun.argv.includes("--apply"));
export const plannedEdits = [...files].map(([path, after]) => [path, original.get(path), after]);
export const planerEdits = plannedEdits.flatMap(([path, before, after]) => {
    const base = prefix.has(path) ? prefix.get(path) : before;
    return base === after || (Buffer.isBuffer(base) && Buffer.isBuffer(after) && base.equals(after)) ? [] : [[path, base, after]];
});
console.log(`Dry-composed ${planerEdits.length} drum-planer files over the sliding miter candidate.`);
