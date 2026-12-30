/** 🔍️ Confirms both reviewed local Pages cohorts can serve their exact retained bytes after a test-only root switch. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { mkdir, mkdtemp, open, readFile, rm, symlink, unlink, writeFile } from "node:fs/promises";
import { createServer } from "node:net";
import { join } from "node:path";
import { once } from "node:events";
import { readPinnedReleaseV1 } from "./release.mjs";

const [committedRoot, currentRoot, baseline, baselinePin, committedPin, currentPin] = process.argv.slice(2);
assert.ok(committedRoot && currentRoot && baseline && baselinePin && committedPin && currentPin, "Provide two roots, the baseline and its pin, and both release pins");
const generated = join(import.meta.dirname, "..", "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "cohort-"));
const linkType = process.platform === "win32" ? "junction" : "dir";
try {
  const marker = "BIM test-only candidate";
  const candidate = join(folder, "candidate");
  await mkdir(candidate);
  await writeFile(join(candidate, "index.html"), marker);
  for (const [cohort, old, releasePin] of [["committed", committedRoot, committedPin], ["current", currentRoot, currentPin]]) {
    const ledger = readPinnedReleaseV1(await readFile(join(old, "release.json")), releasePin, true);
    const [path] = Object.keys(ledger.large);
    assert.ok(path, "The old cohort contains no immutable range test asset");
    const file = await open(join(old, path.slice(1)), "r");
    const first = Buffer.alloc(16);
    const { bytesRead } = await file.read(first, 0, first.length, 0).finally(() => file.close());
    assert.equal(bytesRead, first.length);
    const root = join(folder, cohort);
    await symlink(old, root, linkType);
    const socket = createServer();
    socket.listen(0, "127.0.0.1");
    await once(socket, "listening");
    const { port } = socket.address();
    await new Promise(resolve => socket.close(resolve));
    const server = spawn(process.execPath, [join(import.meta.dirname, "pages-server.mjs"), root, String(port), join(folder, cohort + ".log"), "0", "0", "600", old, candidate, baseline, baselinePin, cohort], { stdio: ["ignore", "pipe", "pipe"] });
    const done = once(server, "close");
    try {
      await new Promise((resolve, reject) => {
        let detail = "";
        const timer = setTimeout(() => reject(Error(`Cohort startup timed out: ${detail.slice(-1000)}`)), 45000);
        const complete = (error) => { clearTimeout(timer); error ? reject(error) : resolve(); };
        server.stderr.on("data", chunk => { detail += String(chunk); });
        server.once("error", complete);
        server.once("exit", code => complete(Error(`Cohort server exited ${code}: ${detail.slice(-1000)}`)));
        server.stdout.on("data", chunk => { if (String(chunk).includes(" on ")) complete(); });
      });
      const base = `http://127.0.0.1:${port}`;
      const get = (path, range) => fetch(new URL(path, base), { signal: AbortSignal.timeout(10000), headers: range ? { Range: range } : {} });
      const assertRange = async () => {
        const response = await get(path, "bytes=0-15");
        assert.equal(response.status, 206);
        assert.match(response.headers.get("content-range"), /^bytes 0-15\/\d+$/u);
        assert.deepEqual(Buffer.from(await response.arrayBuffer()), first);
      };
      await assertRange();
      await unlink(root);
      await symlink(candidate, root, linkType);
      assert.equal(await (await get("/")).text(), marker);
      assert.equal((await get("/storage-worker.js")).status, 404);
      assert.equal((await get("/.git/config")).status, 404);
      await assertRange();
      console.log(JSON.stringify({ cohort, immutableTrees: ledger.trees.length, asset: path, bytes: first.length, gitRefused: true }));
    } finally {
      if (server.exitCode === null && server.signalCode === null) server.kill();
      await done;
    }
  }
} finally { await rm(folder, { recursive: true, force: true }); }
