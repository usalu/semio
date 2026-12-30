import { expect, test } from "bun:test";
import Ajv from "ajv";
import isMatch from "lodash/isMatch";
import { mkdir, mkdtemp, rm, rmdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { COMPONENT_RECEIPT_FILE, encodeComponentReceiptV1 } from "@semio-tech/framework-plugin/describe/component-receipt";
import { PLAY_MODULE_CATALOG_FILE, playModuleCatalogFindingsV1 } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/📦️site/📄pages/🟦️.ts";
import { PLAY_SITE } from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/📇️catalog/🟦️.ts";
import schema from "../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🧩️runtime/🧬️schema/🔣️.json" with { type: "json" };
import cases from "./pages-module.json" with { type: "json" };

const hash = (bytes: string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
const receipt = {
  schema: "semio.plugin.component-receipt/v1",
  pluginId: "architect",
  packageId: "semio:architect",
  target: "wasm32-wasip2",
  toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)",
  profile: "release",
  wasmSha256: "1".repeat(64),
  wasmBytes: 8,
  semanticDescriptorSha256: "2".repeat(64),
  sourceTreeDigest: "3".repeat(64),
  provenanceSha256: "4".repeat(64),
} as const;
const encoded = encodeComponentReceiptV1(receipt);
const bindings = {
  profile: receipt.profile,
  wasmSha256: receipt.wasmSha256,
  wasmBytes: receipt.wasmBytes,
  semanticDescriptorSha256: receipt.semanticDescriptorSha256,
  sourceTreeDigest: receipt.sourceTreeDigest,
  provenanceSha256: receipt.provenanceSha256,
};

test("Pages requires every catalog receipt claim to match the published receipt", async () => {
  const oracle = new Ajv({ strict: false }).compile({ $ref: "#/$defs/PlayModuleCatalogV1", $defs: schema.$defs });
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "m-"));
  const route = "🔌️plugin-modules";
  const moduleRoot = join(root, PLAY_SITE.standalone ? "play" : "modules", route);
  const directory = "architect";
  try {
    await mkdir(join(moduleRoot, directory), { recursive: true });
    await writeFile(join(moduleRoot, directory, COMPONENT_RECEIPT_FILE), encoded);
    for (const row of cases) {
      const field = row.field;
      const module = {
        pluginId: field === "pluginId" ? row.value : receipt.pluginId,
        route,
        directory,
        receipt: field && field !== "pluginId" ? { ...bindings, [field]: row.value } : bindings,
        files: [{ path: COMPONENT_RECEIPT_FILE, sha256: hash(encoded), bytes: Buffer.byteLength(encoded) }],
      };
      const catalog = { schemaVersion: 1, modules: [module] };
      expect(oracle(catalog), String(field)).toBe(true);
      expect(isMatch(receipt, { ...module.receipt, pluginId: module.pluginId }), String(field)).toBe(row.match);
      await writeFile(join(moduleRoot, PLAY_MODULE_CATALOG_FILE), JSON.stringify(catalog));
      const findings = playModuleCatalogFindingsV1(root);
      expect(findings.length === 0, String(field)).toBe(row.match);
    }
  } finally {
    await rm(root, { recursive: true, force: true });
    await rmdir(generated).catch(error => {
      if (error.code !== "ENOTEMPTY" && error.code !== "ENOENT") throw error;
    });
  }
});
