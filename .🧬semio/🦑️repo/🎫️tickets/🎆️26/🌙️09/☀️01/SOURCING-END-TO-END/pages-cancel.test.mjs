import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdir, mkdtemp, rm, truncate, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { captureRelease } from "./stage-pages.mjs";
import { verifyPages } from "./pages-smoke.mjs";
import fixture from "./pages-cancel.json" with { type: "json" };

test("release gate honors cancellation at preflight and never reaches the browser", async () => {
  for (const row of fixture.cases) {
    const controller = new AbortController();
    const reason = new Error(row.reason);
    const seen = [];
    if (row.beforeStart) controller.abort(reason);
    await assert.rejects(verifyPages(fixture.missingCandidate, fixture.absentReceipt, {
      signal: controller.signal,
      progress(phase) {
        seen.push(phase);
        controller.abort(reason);
      },
    }), error => error === reason);
    assert.deepEqual(seen, row.phases);
  }
});


test("release fingerprinting observes cancellation within one large file", async () => {
  const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "pages-capture-cancel-")), manifest = ".semio-artifact.json";
  const files = ["assets.bin", "index.html", "404.html", ".nojekyll"];
  try {
    await writeFile(join(dir, manifest), JSON.stringify({ version: 1, owner: "os-dev:sourcing:react", files }));
    for (const file of files) await writeFile(join(dir, file), "");
    await truncate(join(dir, files[0]), 8 * 1024 ** 2);
    const reason = new Error("cancelled during one asset scan");
    let checkpoints = 0;
    await assert.rejects(captureRelease(dir, { signal: { throwIfAborted() { if (++checkpoints === 9) throw reason; } } }), error => error === reason);
    assert.equal(checkpoints, 9);
  } finally { await rm(dir, { recursive: true, force: true }); }
});

test("release verification refuses a browser artifact before profile work", async () => {
  const { artifact, expectedError } = fixture.releaseInput;
  const root = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  await mkdir(root, { recursive: true });
  const dir = await mkdtemp(join(root, "pages-release-input-"));
  const progress = [];
  try {
    await writeFile(join(dir, ".semio-artifact.json"), JSON.stringify(artifact));
    for (const file of artifact.files) await writeFile(join(dir, file), "");
    await assert.rejects(verifyPages(dir, join(dir, "receipt.json"), { progress: phase => progress.push(phase) }), new RegExp(expectedError, "u"));
    assert.deepEqual(progress, ["Checking release inventory"]);
  } finally { await rm(dir, { recursive: true, force: true }); }
});
