import { writeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🟦️.ts";
import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { gzipSync } from "fflate";
import cases from "./forms-core-custody.json" with { type: "json" };
import { verifyFormsCoresV1 } from "./forms-core-custody.ts";

const wasm = Uint8Array.of(0, 97, 115, 109, 1, 0, 0, 0);
const coreName = "semio_hub_forms_component.core.wasm";
const coreDigest = Buffer.from(await crypto.subtle.digest("SHA-256", wasm)).toString("hex");
const sourceTreeDigest = "1".repeat(64), provenanceSha256 = "2".repeat(64);
const component = {
  schema: "semio.plugin.component-receipt/v1", pluginId: "forms", packageId: "semio:forms",
  profile: "release", target: "wasm32-wasip2", wasmSha256: "3".repeat(64), wasmBytes: 120,
  semanticDescriptorSha256: "4".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",
  sourceTreeDigest, provenanceSha256,
} as const;
const identity = {
  owner: "🌎️hub/🧩️compositions/📋️forms/🧩️component/📦️packages/🦀️rust/Cargo.toml:browser",
  plugin: "forms", package: "semio-hub-forms-component", profile: "release",
  sourceTreeDigest, provenanceSha256, sourceCutDigest: null,
};
const receipt = { version: 1, identity, files: [{ path: coreName, bytes: wasm.length, sha256: coreDigest }] };

for (const row of cases) test(row.name, async () => {
  const parent = join(import.meta.dir, "🗑️generated");
  await mkdir(parent, { recursive: true });
  const dir = await mkdtemp(join(parent, "bc-"));
  try {
    const module = join(dir, "🔌️plugin-modules/📋️forms");
    const producer = join(dir, "receipt.json");
    await mkdir(module, { recursive: true });
    const candidate = row.write === "other-source" ? { ...component, sourceTreeDigest: "7".repeat(64) } : component;
    await writeFile(producer, JSON.stringify(receipt));
    writeComponentReceiptV1(join(module, "🧾️receipt.json"), candidate);
    if (row.write !== "absent") {
      const bytes = row.write === "changed" ? wasm.map((byte, i) => i === 4 ? byte + 1 : byte)
        : row.write === "larger" ? Uint8Array.of(...wasm, 0) : wasm;
      await writeFile(join(module, coreName + ".gz.bin"), gzipSync(bytes));
    }
    if (row.write === "extra") await writeFile(join(module, "semio_hub_forms_component.core2.wasm.gz.bin"), gzipSync(wasm));
    const checked = verifyFormsCoresV1(dir, producer, new AbortController().signal);
    if (row.accept) {
      expect(await checked).toEqual({ sourceCutDigest: null, sourceTreeDigest, componentSha256: component.wasmSha256, cores: 1 });
    } else await expect(checked).rejects.toThrow();
  } finally { await rm(dir, { recursive: true, force: true }); }
});
