import assert from "node:assert/strict";
import { applyPatch, createPatch } from "diff";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";

const edits = new Map();
for (const stage of ["stage-grinder-forstner-adapters.mjs", "stage-replay-cut-shapes.mjs"]) {
    const {plannedEdits} = await import("./" + stage);
    for (const [path, before, after] of plannedEdits) {
        const previous = edits.get(path);
        if (!previous) { edits.set(path, [before, after]); continue; }
        assert.equal(previous[0], before, path);
        const joined = applyPatch(previous[1], createPatch(path, before, after));
        assert.notEqual(joined, false, path);
        edits.set(path, [before, joined]);
    }
}
const kernelPath = [...edits.keys()].find(path => path.includes("🪚️cut-shapes"));
assert(kernelPath);
const [kernelBefore, kernel] = edits.get(kernelPath);
const docstrings = kernel
    .replace("pub fn biscuit_shape", "/// 🌙️ Subtracts the edge crescent and returns the placed closed solid and precise volume.\npub fn biscuit_shape")
    .replace("pub fn forstner_shape", "/// 💠 Subtracts the flat bore and center spur and returns precise remaining volume.\npub fn forstner_shape");
const rustfmt = "/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt";
const formatted = Bun.spawnSync([rustfmt, "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(docstrings), stderr: "pipe"});
assert.equal(formatted.exitCode, 0, formatted.stderr.toString());
edits.set(kernelPath, [kernelBefore, formatted.stdout.toString()]);
const read = path => readFile(path).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return null;
});
async function verify(path, before) {
    assert(resolve(path).length <= 256, path);
    const current = await read(path);
    if (before === null) assert.equal(current, null, path);
    else assert(current?.equals(Buffer.from(before)), path + " changed. Rebase before writing.");
}
for (const [path, [before, after]] of edits) {
    await verify(path, before);
    const parsed = Bun.spawnSync([rustfmt, "--edition", "2024", "--config", "skip_children=true", "--emit", "stdout"], {stdin: Buffer.from(after), stdout: "ignore", stderr: "pipe"});
    assert.equal(parsed.exitCode, 0, path + " " + parsed.stderr.toString());
}
const mount = Bun.argv.includes("--mount");
if (mount) {
    for (const [path, [before, after]] of edits) {
        await verify(path, before);
        if (before === null) await mkdir(dirname(path), {recursive: true});
        await writeFile(path, after, before === null ? {flag: "wx"} : undefined);
    }
}
console.log((mount ? "Mounted " : "Verified ") + edits.size + " bounded replay owner paths.");
