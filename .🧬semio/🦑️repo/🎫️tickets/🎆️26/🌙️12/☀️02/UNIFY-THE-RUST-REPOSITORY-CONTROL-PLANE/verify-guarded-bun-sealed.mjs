/** 🧪 Isolates guarded Bun qualification from later live namespace declarations. */
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { lstatSync, mkdtempSync, readFileSync, readdirSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const [candidate, cut, origin] = process.argv.slice(2).map(value => resolve(value));
const receipt = JSON.parse(readFileSync(join(dirname(candidate), "release-source.json"), "utf8"));
const source = JSON.parse(readFileSync(join(cut, ".snapshot.json"), "utf8"));
assert.equal(receipt.source, source.digest);
assert.equal(source.origin, origin);
const scratch = mkdtempSync(join(import.meta.dir, "🗑️generated", "gb-"));
try {
    const markers = new Map([["package.json", '{"workspaces":[]}'], ["📋️project.json", "{}"]]);
    for (const [file, text] of markers) writeFileSync(join(scratch, file), text);
    for (const name of readdirSync(cut)) {
        if (markers.has(name) || ["node_modules", ".snapshot.json", ".snapshot.rows"].includes(name)) continue;
        const path = join(cut, name);
        symlinkSync(path, join(scratch, name), lstatSync(path).isDirectory() ? "dir" : "file");
    }
    const result = spawnSync(process.execPath, [join(import.meta.dir, "verify-guarded-bun-public.mjs"),
        candidate, scratch], { stdio: "inherit", timeout: 90000,
        env: { ...process.env, SEMIO_MACHINE_STATE_DIRECTORY: join(origin, ".cache") } });
    if (result.error) throw result.error;
    process.exitCode = result.status ?? 1;
} finally {
    rmSync(scratch, { recursive: true, force: true });
}
