/** 🧪 Check browser renderer evidence with redirected, missing and stale module responses. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { loadRendererProof, rendererMarkers } from "./browser-renderer-receipt.mjs";

const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const sha256 = value => createHash("sha256").update(value).digest("hex");
const origin = "http://127.0.0.1:6022/";

test("binds browser module requests and transformed bytes to unchanged sources", async () => {
  const root = resolve(generated, "../../../../../../../..");
  const scratch = mkdtempSync(join(generated, "renderer-proof-"));
  try {
    const sourceHashes = {};
    const responses = new Map();
    for (const [source, marker] of Object.entries(rendererMarkers)) {
      const file = join(root, source);
      sourceHashes[source] = sha256(readFileSync(file));
      responses.set(new URL(source, origin).href, marker.replace("undefined", "void 0"));
    }
    const manifest = join(scratch, "inputs.json");
    writeFileSync(manifest, JSON.stringify(sourceHashes));
    const requested = [...responses.keys()];
    let fetches = 0;
    const fetchModule = async url => {
      fetches++;
      return new Response(responses.get(url), { headers: { "content-type": "text/javascript" } });
    };
    const proof = loadRendererProof(root, manifest);
    const report = await proof.capture(origin, requested, fetchModule);
    assert.deepEqual(Object.values(report.modules).map(value => value.sha256), [...responses.values()].map(sha256));
    assert.equal(report.manifestSha256, sha256(JSON.stringify(sourceHashes)));
    assert.equal(fetches, requested.length);
    await assert.rejects(proof.capture(origin, requested.slice(1), fetchModule), /did not request/);
    await assert.rejects(proof.capture(origin, requested.map(url => url.replace("6022", "9999")), fetchModule), /did not request/);
    responses.set(requested[0], "stale transform");
    await assert.rejects(proof.capture(origin, requested, fetchModule), /patch signature/);
    sourceHashes[Object.keys(sourceHashes)[0]] = "0".repeat(64);
    writeFileSync(manifest, JSON.stringify(sourceHashes));
    await assert.rejects(proof.capture(origin, requested, fetchModule), /manifest changed/);
    assert.throws(() => loadRendererProof(root, manifest), /Source changed/);
  } finally {
    rmSync(scratch, { recursive: true, force: true });
  }
});
