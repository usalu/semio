import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import { blake3 } from "@noble/hashes/blake3.js";
import { deliverRetainedZipPlan } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⚡️host-effects/📤️export-effects/🗜️retained-zip/🟦️.ts";
import { beginCurrentByteFileReadV1 } from "@semio-tech/framework/browser-bundle/document-query";
import { BYTE_CHUNK_BYTES, BYTE_NODE_CHILDREN, writeByteFile } from "../../../../../../../🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🟦️.ts";

import { pickPortableCatalogV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🎒️portable-catalog/🟦️.ts";

import { composeOriginalBrepGlbV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🟦️.ts";

const [planPath, meshPath, outputPath, mode] = process.argv.slice(2);
if (planPath === "--compose-preview") {
  const preview = new File([await readFile(meshPath)], "preview.glb");
  const source = new File([await readFile(outputPath)], "source.sbrep");
  const output = await composeOriginalBrepGlbV1(preview, source, 3 * 1024 * 1024, {
    signal: new AbortController().signal, progress() {},
  });
  await writeFile(mode, new Uint8Array(await output.arrayBuffer()));
  process.exit(0);
}

const glb = await readFile(meshPath);
const blobs = new Map<string, Uint8Array>();
const file = await writeByteFile(glb.length, async (from, to) => glb.subarray(from, to), async pages => {
  for (const { hash, bytes } of pages) {
    assert.equal(hash, Buffer.from(blake3(bytes)).toString("hex"));
    blobs.set(hash, bytes);
  }
});
const ref = `${file.root}:${file.byteSize}b`;
const url = `semio-blob:${ref}`;
const receipt = { version: 1, generation: "7", incarnation: "19", revision: "b".repeat(64) };
const controller = new AbortController();
if (planPath === "--reference") {
  console.log(url);
  process.exit(0);
}
const plan = await readFile(planPath, "utf8");
const parts: Uint8Array[] = [];
const queries: string[] = [], loads: string[] = [];
await deliverRetainedZipPlan("proof.zip", "application/zip", plan, {
  signal: controller.signal,
  active: () => true,
  beginRead: revision => beginCurrentByteFileReadV1(async request => {
    assert.ok(request === "identity" || request === url);
    queries.push(request);
    return JSON.stringify({ ...receipt, references: request === "identity" ? [] : [ref] });
  }, async hash => { loads.push(hash); return blobs.get(hash); }, { signal: controller.signal, active: () => true }, revision),
  sinkFactory: async () => ({
    write: async chunk => { parts.push(chunk); },
    close: async () => { await writeFile(outputPath, Buffer.concat(parts)); },
    abort: async reason => { throw reason; },
  }),
});

if (mode === "--roundtrip") {
  const name = "proof.puzzle-catalog.zip";
  const archive = new File([Uint8Array.from(await readFile(outputPath))], name, { type: "application/zip" });
  const expected = JSON.parse(plan).entries[0].text;
  let kept = 0;
  const picked = await pickPortableCatalogV1(archive, JSON.parse(expected).schema, {
    signal: controller.signal, progress: () => undefined,
    keepVerified: async (member, claim) => {
      const checked = new Uint8Array(await member.arrayBuffer());
      assert.deepEqual(claim, { byteSize: checked.length, contentBlake3: Buffer.from(blake3(checked)).toString("hex") });
      kept++;
      assert.deepEqual(Buffer.from(await member.arrayBuffer()), glb);
      return url;
    },
  });
  assert.equal(kept, 1);
  assert.equal(picked.contents, expected);
  assert.deepEqual(picked.references, [url]);
  const windows = Math.ceil(glb.length / BYTE_CHUNK_BYTES);
  assert.deepEqual(queries, ["identity", ...Array<string>(2 * windows).fill(url), "identity"]);
  if (windows > 1 && windows <= BYTE_NODE_CHILDREN) {
    assert.equal(loads.filter(hash => hash === file.root).length, 1);
    assert.equal(loads.length, windows + 1);
  }
  console.log(JSON.stringify({ meshBytes: glb.length, archiveBytes: archive.size, tree: file.root, windows, blobLoads: loads.length, authorizationQueries: queries.length }));
}
