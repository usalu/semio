import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdir, mkdtemp, readFile, rm, symlink, writeFile} from "node:fs/promises";
import {dirname, join, resolve} from "node:path";
import {pathToFileURL} from "node:url";

const [moduleDirectory, executable, scratch] = process.argv.slice(2).map(p => resolve(p));
const fixture = JSON.parse(await readFile(join(moduleDirectory, "🧪️tests/cases.json"), "utf8"));
const {walkRemoteCacheDirectoryV1} = await import(pathToFileURL(join(moduleDirectory, "../🟦️.ts")).href);
const root = await mkdtemp(join(scratch, "cache-usage-"));
const scan = (path, ...args) => spawnSync(executable, [path, ...args], {encoding:"utf8", timeout:10000});
const counts = async (rows, bytes) => {
    assert.deepEqual(await walkRemoteCacheDirectoryV1(root, () => {}), {entries:rows, bytes});
    const result = scan(root);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.stdout.trim(), [rows, bytes].join(" "));
};
try {
    assert.equal(scan(join(root, "absent")).stdout.trim(), "absent");
    await counts(0, 0);
    for (const [file, size] of Object.entries(fixture.files)) {
        const path = join(root, file);
        await mkdir(dirname(path), {recursive:true});
        await writeFile(path, new Uint8Array(size));
    }
    for (const [file, target] of Object.entries(fixture.links)) {
        try {
            await symlink(target, join(root, file), file.endsWith("link") ? "file" : "dir");
        } catch (error) {
            if (process.platform !== "win32" || error.code !== "EPERM") throw error;
        }
    }
    assert.equal(scan(join(root, "ignore")).stdout.trim(), "absent");
    await counts(fixture.expected.entries, fixture.expected.bytes);
    for (let i=0; i<128; ++i) await writeFile(join(root,"default/cas/ab",String(i)), new Uint8Array(i));
    await counts(132, 8152);
    const cancelled = scan(root, "2");
    assert.equal(cancelled.status, 1, cancelled.stderr);
    assert.match(cancelled.stderr, /cancelled/);
    console.log("Store usage matched the independent TS walker for empty, mixed and 132-entry stores; missing paths, non-directories and mid-scan cancellation passed.");
} finally {
    await rm(root,{recursive:true,force:true});
}
