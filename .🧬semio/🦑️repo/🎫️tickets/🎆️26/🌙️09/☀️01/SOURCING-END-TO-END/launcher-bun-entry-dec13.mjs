import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join, resolve} from "node:path";
import {fileURLToPath, pathToFileURL} from "node:url";

const {publishBunShimV1} = await import(pathToFileURL(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher/🚪️shims/🟨️.mjs")).href);
const generate = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
const directory = mkdtempSync(join(generate, "bun-entry-law-"));
try {
    const expected = ["tools", "exec", "bun", "--", "run", "space sample", "$literal"];
    assert.deepEqual(publishBunShimV1(directory, "darwin").published, ["bun"]);
    assert.deepEqual(publishBunShimV1(directory, "win32").published, ["bun.cmd"]);
    assert.deepEqual(publishBunShimV1(directory, "linux").current, ["bun"]);
    const windows = readFileSync(join(directory, "bun.cmd"), "utf8");
    assert.match(windows, /^repo tools exec bun -- %\*\r?$/m);
    assert.match(windows, /^exit \/b %ERRORLEVEL%\r?$/m);
    if (process.platform !== "win32") {
        const owner = join(directory, "repo");
        writeFileSync(owner, "#!" + process.execPath + "\nconsole.log(JSON.stringify(process.argv.slice(2)));\nprocess.exit(7);\n");
        chmodSync(owner, 0o755);
        const child = spawnSync(join(directory, "bun"), expected.slice(4), {cwd: directory, env: {...process.env, PATH: directory}, encoding: "utf8"});
        assert.equal(child.status, 7);
        assert.deepEqual(JSON.parse(child.stdout), expected);
    }
    writeFileSync(join(directory, "bun.cmd"), "foreign");
    assert.deepEqual(publishBunShimV1(directory, "win32").refused, ["bun.cmd"]);
    assert.equal(readFileSync(join(directory, "bun.cmd"), "utf8"), "foreign");
    console.log("Both Bun shim publications, POSIX forwarding, exit and foreign-entry protection passed");
} finally {
    rmSync(directory, {recursive: true, force: true});
}
