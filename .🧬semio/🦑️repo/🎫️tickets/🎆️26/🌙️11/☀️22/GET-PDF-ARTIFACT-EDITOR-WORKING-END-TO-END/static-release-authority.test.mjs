import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { readStaticRelease } from "./static-release-authority.mjs";
import { staticCoreDirectory } from "./static-core-proof.mjs";
import { snapshotSite } from "./static-site-seal.mjs";

const cases = JSON.parse(await readFile(new URL("./static-release-authority.json", import.meta.url), "utf8"));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
const sha = value => createHash("sha256").update(value).digest("hex");
for (const [name, change, accepted] of cases) test(name, async () => {
  const root = await mkdtemp(join(generated, "release-check-"));
  const site = join(root, "candidate"), capture = join(root, "capture.json"), proof = join(root, "proof.json"), seal = join(root, "seal.json");
  try {
    await mkdir(site);
    const index = join(site, "index.html");
    await writeFile(index, "original page");
    const raw = "semio_hub_stdio_pdf_1_7_editor_prototype_component.core.wasm";
    const coreDirectory = join(site, staticCoreDirectory.slice(1));
    await mkdir(coreDirectory, { recursive:true });
    if (change !== "missing-asset") await writeFile(join(coreDirectory, raw), "test file");
    const bytes = JSON.stringify({ schema:"semio.cargo.capture/v1", exit:{ status:0 }});
    const digest = sha(bytes);
    const different = sha("different");
    const component = sha("component");
    const verified = await snapshotSite(site, digest);
    const inventory = { ...verified, site:"candidate" };
    const binding = { schema:"semio.pdf.pages-core-proof/v1", captureSha256:digest,
      componentSha256:component, directory:staticCoreDirectory,
      files:{ [raw]:{ sha256:sha("test file"), bytes:9, raw, stagedSha256:sha("test file") } } };
    let content = bytes;
    if (change === "failed") content = JSON.stringify({ schema:"semio.cargo.capture/v1", exit:{ status:1 }});
    if (change === "capture") content = bytes + "\n";
    if (change === "proof") binding.captureSha256 = different;
    if (change === "asset") binding.files[raw].sha256 = different;
    if (change === "seal") inventory.captureSha256 = different;
    if (change === "name") inventory.site = "other";
    if (change === "site") await writeFile(index, "changed page!");
    await writeFile(capture, content);
    if (change !== "missing") await writeFile(proof, JSON.stringify(binding));
    await writeFile(seal, JSON.stringify(inventory));
    const checking = readStaticRelease({ site, capture, proof, seal });
    if (accepted) assert.deepEqual(await checking, { ...verified, component });
    else await assert.rejects(checking);
  } finally { await rm(root,{force:true,recursive:true}); }
});
