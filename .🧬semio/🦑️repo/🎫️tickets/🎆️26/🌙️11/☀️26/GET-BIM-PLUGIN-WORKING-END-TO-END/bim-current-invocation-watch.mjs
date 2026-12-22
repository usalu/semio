import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { main, publicationModuleV1 } from "./bim-acceptance-runner.mjs";
import { componentRunsV1, matchingCompilerReceiptV1, SUCCESSOR_INPUTS_V1 } from "./bim-successor-publication.mjs";

const [logPath, producer, sourceRoot, cut, ...extra] = process.argv.slice(2);
assert.equal(extra.length, 0);
assert.match(producer ?? "", /^[1-9]\d*$/u);
assert.match(cut ?? "", /^[a-f0-9]{64}$/u);
const workspace = process.cwd();
assert.equal(JSON.parse(await readFile(join(sourceRoot, ".snapshot.json"), "utf8")).digest, cut);
const modulePath = await publicationModuleV1(workspace, { "--publication": "source-cut", "--source-cut": cut });
const pins = JSON.parse(await readFile(new URL("./bim-browser-export-pins.json", import.meta.url), "utf8"));
const writerDigests = [
  "32913bd4a556806be10af2a05bf2069180d32c4d3c1889aee6464bc7e818af31",
  "2abbf237bebde73e292e0f8cb6ac17a9e7b54881bf230d96c051473d36c4d423",
];
assert.equal(writerDigests.length, SUCCESSOR_INPUTS_V1.length);
pins.push(...SUCCESSOR_INPUTS_V1.map((path, index) => [path, writerDigests[index]]));
const controller = new AbortController();
const interrupt = () => controller.abort(new Error("BIM browser watcher interrupted"));
process.once("SIGINT", interrupt);
process.once("SIGTERM", interrupt);
try {
  const deadline = Date.now() + 120 * 60_000;
  let previousState;
  let ready;
  while (Date.now() < deadline) {
    controller.signal.throwIfAborted();
    process.kill(Number(producer), 0);
    const log = await readFile(resolve(logPath), "utf8");
    const origins = new Set([...log.matchAll(/^\[dev\] serving bim for agent [^\r\n]+ at (http:\/\/127\.0\.0\.1:[1-9]\d*)\s*$/gmu)].map(row => row[1]));
    assert.ok(origins.size <= 1, "The selected invocation identified multiple BIM origins");
    const [origin] = origins;
    const local = await readFile(join(modulePath, "🧾️receipt.json"), "utf8").then(JSON.parse, error => {
      if (error.code === "ENOENT") return undefined;
      throw error;
    });
    const state = origin ? "awaiting-cut-publication" : "awaiting-browser-origin";
    if (origin && local) {
      const url = new URL("/🔌️plugin-modules/🏬️bim/🧾️receipt.json", origin);
      const response = await fetch(url, { signal: AbortSignal.any([controller.signal, AbortSignal.timeout(3000)]) });
      assert.equal(response.status, 200);
      assert.deepEqual(await response.json(), local, "Served receipt must match the selected source cut");
      assert.equal(local.pluginId, "bim");
      assert.match(local.wasmSha256, /^[a-f0-9]{64}$/u);
      const provenance = await matchingCompilerReceiptV1(logPath, await componentRunsV1(workspace), sourceRoot, local.wasmSha256);
      ready = { origin, provenance, sha256: local.wasmSha256 };
      break;
    }
    if (state !== previousState) console.log(JSON.stringify({ state, producer, cut }));
    previousState = state;
    await delay(10_000, undefined, { signal: controller.signal });
  }
  assert.ok(ready, "The selected BIM browser invocation did not publish before its deadline");
  console.log(JSON.stringify({ state: "starting-acceptance", cut, ...ready }));
  await main([
    "--url", ready.origin, "--source-root", sourceRoot, "--source-cut", cut, "--publication", "source-cut",
    "--provenance", ready.provenance, "--component-sha256", ready.sha256,
    ...pins.flatMap(([path, hash]) => ["--source-sha256", `${hash}=${path}`]),
    "--ifc-reader", "installed", "--scenario", "demo-edited", "--scenario", "house-viewer",
    "--scenario", "house", "--scenario", "office", "--formats", "all", "--keep-going",
  ]);
} finally {
  process.removeListener("SIGINT", interrupt);
  process.removeListener("SIGTERM", interrupt);
}
