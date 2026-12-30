/** 🧰️ Rebuilds the corrected Canvas2D startup host with the verified guest. */
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { withProjectedCheckoutSnapshotV1, checkoutSnapshotBaseV1, checkoutSnapshotIdV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const workspace = process.cwd();
const ticket = import.meta.dir;
const sourceDigest = "87f0d2d87cbb3a561ca759ea06782077e8c6971fc19cb8c5ad02c53f8ccf625c";
const guest = "4cacfb59350587d5dda5b0a52fa9f49f17c35f73afa288543aae054548c6854a";
const guestRun = "20261228T111450692Z-41974-b43xr3";
const base = join(checkoutSnapshotBaseV1(workspace), checkoutSnapshotIdV1(sourceDigest));
const shell = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const amendments = [];
const amendmentBytes = new Map();
for (const [file, requirement, replacement] of [
  ["🔁️contributions-refresh/🟦️.ts", "const panelStores = publishPanelBodiesV1(\n          builtNodeStoreCacheRef.current,\n          panelTabLeaves", "const panelStores = publishPanelBodiesV1(\n          builtNodeStoreCacheRef.current,\n          layoutSeedKey,\n          panelTabLeaves"],
  ["🛫️spawned-session/🔶️document-services/🟦️.ts", "publishPanelBodiesV1(builtNodeStoreCacheRef.current, Object.entries(panelBodies))", "publishPanelBodiesV1(builtNodeStoreCacheRef.current, spawnedSeed, Object.entries(panelBodies))"],
]) {
  const path = join(shell, file);
  const old = await readFile(join(base, path));
  assert.equal(old.toString().split(requirement).length, 2);
  assert.ok((await readFile(join(workspace, path), "utf8")).includes(replacement));
  const revised = Buffer.from(old.toString().replace(requirement, replacement));
  amendments.push({ path, before: sha(old), after: sha(revised) });
  amendmentBytes.set(path, revised);
}
const controller = new AbortController();
const abort = () => controller.abort();
const argsFor = (...args) => ["tools", "exec", "--light", "--language=en", "bun", "--", join(ticket, "stage-layout-catalog.ts"), ...args];
const env = { ...process.env };
for (const key of ["SEMIO_RUN_ID", "SEMIO_RUN_DIRECTORY", "SEMIO_TOOL_RUN"]) delete env[key];
const run = args => new Promise((ok, fail) => {
  const child = spawn("repo", args, { stdio: ["ignore", "pipe", "pipe"], signal: controller.signal, cwd: workspace, env });
  let runId;
  const observe = (source, destination) => {
    let first = "";
    source.on("data", data => {
      destination.write(data);
      if (!runId && first.length < 32768) {
        first += data.toString();
        runId = /\bRun (\d{8}T\d{9}Z-\d+-[a-z0-9]+):/.exec(first)?.[1];
      }
    });
  };
  observe(child.stdout, process.stdout);
  observe(child.stderr, process.stderr);
  child.once("error", fail);
  child.once("close", code => {
    if (code === 0 && runId) ok(runId);
    else fail(new Error("Retained build or package failed: " + (code ?? "signal")));
  });
});
process.once("SIGINT", abort);
process.once("SIGTERM", abort);
try {
  await withProjectedCheckoutSnapshotV1({
    workspace, sourceDigest, amendments, amendmentBytes, signal: controller.signal,
    onProgress: event => console.log(event.text),
  }, async snapshot => {
    console.log(JSON.stringify({ retainedHost: snapshot.digest, root: snapshot.root, guest, amendments }));
    const build = await run(argsFor("build-layout-react-release", "--source-cut=" + snapshot.digest));
    const pack = await run(argsFor("pack-layout-inventory", build, snapshot.digest, guestRun, guest, "c-pan"));
    console.log(JSON.stringify({ build, pack, retainedHost: snapshot.digest, guest }));
  });
} catch (error) {
  if (!controller.signal.aborted) throw error;
} finally {
  process.off("SIGINT", abort);
  process.off("SIGTERM", abort);
}
