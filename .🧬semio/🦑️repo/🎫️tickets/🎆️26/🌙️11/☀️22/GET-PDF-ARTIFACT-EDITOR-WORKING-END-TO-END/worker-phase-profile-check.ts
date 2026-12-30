import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { createHash } from "node:crypto";
import { chromium } from "./journey-kit.ts";
import { workerProfiles } from "./worker-phase-profile.ts";

const port = 9344;
const body = [
  1, 1, 127,
  2, 64, 3, 64, 32, 0, 69, 13, 1,
  32, 1, 32, 0, 106, 33, 1, 32, 0, 65, 1, 107, 33, 0, 12, 0,
  11, 11, 32, 1, 11,
];
const wasm = Uint8Array.from([
  0, 97, 115, 109, 1, 0, 0, 0,
  1, 6, 1, 96, 1, 127, 1, 127,
  3, 2, 1, 0,
  7, 7, 1, 3, 114, 117, 110, 0, 0,
  10, body.length + 2, 1, body.length, ...body,
]);
const digest = createHash("sha256").update(wasm).digest("hex");
const output = join(import.meta.dir, "🗑️generated", "worker-profile-wasm-smoke.json");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("<!doctype html>", { headers: { "content-type": "text/html" } }) });
const browser = await chromium.launch({ args: [`--remote-debugging-port=${port}`] }).catch(error => { server.stop(true); throw error; });
try {
  const page = await browser.newPage();
  await page.goto(server.url.href);
  const checkpoint = await workerProfiles(port);
  await page.evaluate(wasmBytes => {
    const source = `const binary = new Uint8Array(${JSON.stringify(wasmBytes)});
    let run;
    self.onmessage = async ({ data }) => {
      run ??= (await WebAssembly.instantiate(binary)).instance.exports.run;
      const until = performance.now() + data;
      while (performance.now() < until) run(1000000);
      self.postMessage("finished");
    };`;
    const url = URL.createObjectURL(new Blob([source], { type: "text/javascript" }));
    (window as Window & { profileSmokeWorkers?: Worker[] }).profileSmokeWorkers = [new Worker(url), new Worker(url)];
  }, Array.from(wasm));
  const exercise = async () => {
    await page.evaluate(async () => {
      const workers = (window as Window & { profileSmokeWorkers?: Worker[] }).profileSmokeWorkers;
      if (!workers) throw new Error("Missing test workers");
      await Promise.all(workers.map(worker => new Promise(resolve => {
        worker.addEventListener("message", resolve, { once: true });
        worker.postMessage(300);
      })));
    });
  };
  await exercise();
  await exercise();
  await checkpoint("first");
  await exercise();
  await checkpoint("second", output);
  const proof = JSON.parse(await readFile(output, "utf8"));
  assert.deepEqual(proof.failures, []);
  assert.deepEqual(proof.windows.map((window: { phase: string }) => window.phase), ["first", "second"]);
  for (const window of proof.windows) {
    assert.equal(window.profiles.length, 2);
    assert.equal(new Set(window.profiles.map((profile: { target: string }) => profile.target)).size, 2);
    assert.equal(new Set(window.profiles.map((profile: { url: string }) => profile.url)).size, 1);
    for (const { profile, scripts } of window.profiles) {
      assert.ok(profile.samples.length > 10);
      const script = scripts.find((entry: { hash: string }) => entry.hash === digest);
      assert.ok(script, JSON.stringify(scripts));
      assert.ok(profile.nodes.some((node: { callFrame: { scriptId: string; functionName: string } }) => node.callFrame.scriptId === script.scriptId && /wasm-function\[0\]/u.test(node.callFrame.functionName)));
    }
  }
  console.log("Both windows captured SHA-256-bound Wasm samples from two distinct workers sharing one URL");
} finally {
  server.stop(true);
  await browser.close();
}
