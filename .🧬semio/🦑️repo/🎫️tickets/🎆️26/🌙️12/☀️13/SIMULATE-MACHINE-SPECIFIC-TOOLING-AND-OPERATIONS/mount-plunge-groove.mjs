import assert from "node:assert/strict";
import { readFile, mkdir, writeFile } from "node:fs/promises";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { applyPatch, diffArrays, parsePatch } from "diff";

const apply = Bun.argv.includes("--mount");
const home = import.meta.dir;
const stages = [
    "stage-plunge-groove-wire.mjs", "stage-plunge-groove-catalog.mjs",
    "stage-plunge-groove-planning.mjs", "stage-plunge-groove-replay.mjs",
    "stage-plunge-groove-preview.mjs",
];
const groups = await Promise.all(stages.map(async name => (await import(join(home, name))).plannedEdits));
const patchSets = [
    ["plunge-groove-combined.patch", "plunge-groove-anchors.json"],
    ["plunge-editor-combined.patch", "plunge-editor-anchors.json"],
];
async function readPatch([name, keys]) {
    const hashes = await Bun.file(join(home, keys)).json();
    const patches = parsePatch(await Bun.file(join(home, name)).text());
    return Promise.all(patches.map(async patch => {
        const path = (patch.oldFileName === "/dev/null" ? patch.newFileName : patch.oldFileName).slice(2);
        const before = await Bun.file(path).exists() ? await readFile(path, "utf8") : null;
        const hash = before === null ? null : createHash("sha256").update(before).digest("hex");
        assert.equal(hash, hashes[path], path);
        const after = applyPatch(before ?? "", patch);
        assert.equal(typeof after, "string", path);
        return [path, before, after];
    }));
}
groups.push(...await Promise.all(patchSets.map(readPatch)));
const grouped = new Map();
for (const [file, before, after] of groups.flat()) {
    assert(resolve(file).length <= 256, file);
    const previous = grouped.get(file);
    if (previous) {
        assert.equal(before, previous.before, file);
        previous.results.push(after);
    } else {
        grouped.set(file, { before, results: [after] });
    }
}
function changes(before, after) {
    const chunks = diffArrays(before, after);
    const ranges = [];
    let line = 0;
    let range = null;
    for (const chunk of chunks) {
        if (chunk.added || chunk.removed) {
            range ??= { begin: line, end: line, add: [] };
            if (chunk.removed) {
                line += chunk.value.length;
                range.end = line;
            } else {
                range.add.push(...chunk.value);
            }
        } else {
            if (range) ranges.push(range);
            range = null;
            line += chunk.value.length;
        }
    }
    if (range) ranges.push(range);
    return ranges;
}
const prepared = [...grouped].map(([file, { before, results }]) => {
    if (results.length === 1) return [file, before, results[0]];
    assert.equal(typeof before, "string", file);
    assert(results.every(result => typeof result === "string"), file);
    const source = before.split("\n");
    const ranges = results.flatMap(result => changes(source, result.split("\n"))).sort((a, b) => b.begin-a.begin);
    let next = source.length + 1;
    for (const { begin, end, add } of ranges) {
        assert(end <= next && begin < next, "Overlapping projected changes in " + file + " at original line " + (begin+1));
        source.splice(begin, end-begin, ...add);
        next = begin;
    }
    return [file, before, source.join("\n")];
});
async function check(file, before) {
    const actual = await Bun.file(file).exists() ? await readFile(file, typeof before === "string" ? "utf8" : undefined) : null;
    assert.deepEqual(actual, before, file);
}
for (const [file, , after] of prepared) {
    if (!file.endsWith(".rs")) continue;
    const syntax = Bun.spawnSync(
        ["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt", "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"],
        { stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe" },
    );
    assert.equal(syntax.exitCode, 0, file + " " + syntax.stderr.toString());
}
await Promise.all(prepared.map(([file, before]) => check(file, before)));
if (apply) {
    for (const [file, before, after] of prepared) {
        if (before === null) await mkdir(dirname(file), { recursive: true });
        await check(file, before);
        await writeFile(file, after);
    }
}
console.log((apply ? "Mounted " : "Verified ") + prepared.length + " combined stopped groove files");
