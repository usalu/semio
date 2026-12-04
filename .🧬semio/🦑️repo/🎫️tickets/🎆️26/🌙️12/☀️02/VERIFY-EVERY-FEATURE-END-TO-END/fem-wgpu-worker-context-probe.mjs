import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const script = fileURLToPath(import.meta.url);
const workspace = resolve(dirname(script), "../../../../../../..");
const wgpu = resolve(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu");
const bundle = join(wgpu, "📦️packages/🦀️rust");
if (process.argv[2] === "--probe-one") {
  const { renderFrameWorker } = await import(pathToFileURL(join(wgpu, "🎞️frame-worker/🏗️builder/🟦️.ts")).href);
  const start = performance.now();
  const { content } = await renderFrameWorker(bundle);
  assert.doesNotMatch(content, /[0-9a-f]{64}/u);
  console.log(JSON.stringify({ cwd: process.cwd(), bytes: Buffer.byteLength(content), sha256: createHash("sha256").update(content).digest("hex"), elapsedMs: Math.round(performance.now() - start) }));
} else {
  const contexts = [
    { cwd: workspace, env: {} },
    { cwd: bundle, env: { SEMIO_RENDERER: "wgpu", S_OS_PORT: "6118", CARGO_TARGET_DIR: join(workspace, "target-cross-context-probe") } },
    { cwd: dirname(workspace), env: { SEMIO_RENDERER: "react", S_OS_PORT: "6018", NODE_ENV: "production" } },
  ];
  const rows = [];
  for (const context of contexts) {
    const outcome = Bun.spawnSync([process.execPath, script, "--probe-one"], { cwd: context.cwd, env: { ...process.env, ...context.env, SEMIO_WORKSPACE_ROOT: workspace }, stdout: "pipe", stderr: "pipe" });
    assert.equal(outcome.exitCode, 0, outcome.stderr.toString());
    const row = JSON.parse(outcome.stdout.toString());
    assert.equal(row.cwd, context.cwd);
    rows.push(row);
  }
  assert.equal(new Set(rows.map(row => row.sha256)).size, 1);
  console.log(JSON.stringify(rows, null, 2));
}
