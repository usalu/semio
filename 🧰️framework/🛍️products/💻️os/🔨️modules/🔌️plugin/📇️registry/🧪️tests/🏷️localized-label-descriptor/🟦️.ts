/** 🏷️ A descriptor whose manifest label is a localized label decodes; a plain string label is refused. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { validateSemanticCatalogDescriptorValue } from "../../✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const pdf = new URL("../../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json", import.meta.url);
const identity = { pluginId: "stdio-pdf", packageId: "semio:stdio-pdf", role: "plugin", dependsOn: ["stdio"] } as const;

test("localized manifest label decodes and a string label is refused", () => {
  const descriptor = JSON.parse(readFileSync(pdf, "utf8"));
  expect(() => validateSemanticCatalogDescriptorValue(identity, descriptor)).not.toThrow();
  const plain = { ...descriptor, manifest: { ...descriptor.manifest, label: "PDF" } };
  expect(() => validateSemanticCatalogDescriptorValue(identity, plain)).toThrow();
});

test("Remodel's localized descriptor enters the deployed catalog with an exact canonical Pack", async () => {
  const { fileURLToPath } = await import("node:url");
  const { resolve } = await import("node:path");
  const { default: Ajv } = await import("ajv");
  const { parseCompiledComponentOwnerV1 } = await import("../../🔎️discovery/🟦️.ts");
  const { parseDeployedRegistryEntryV1 } = await import("../../🔎️discovery/🧬️schema/🟦️.ts");
  const { validateCatalogDescriptorPair } = await import("../../✅️catalog-verification/🧬️descriptor-pair/📁️filesystem/🟦️.ts");
  const root = fileURLToPath(new URL("../../../../../../../../", import.meta.url));
  const manifest = resolve(root, "🌎️hub/🧩️compositions/📸️remodel/🧩️component/📦️packages/🦀️rust/Cargo.toml");
  const row = parseDeployedRegistryEntryV1(parseCompiledComponentOwnerV1(manifest, root));
  expect(row.pluginId).toBe("remodel");
  const pair = validateCatalogDescriptorPair(row, root);
  const label = (pair.descriptor.manifest as { label: unknown }).label;
  const schema = { type: "object", required: ["native", "reuse"], additionalProperties: false, properties: Object.fromEntries(["native", "reuse"].map(key => [key, { type: "object", required: ["en", "de"], additionalProperties: false, properties: { en: { const: "Remodel" }, de: { const: "Umbau" } } }])) };
  expect(new Ajv({ strict: false }).compile(schema)(label)).toBe(true);
});

test("descriptor tags follow the canonical manifest schema and unknown fields remain refused", async () => {
  const { default: Ajv } = await import("ajv");
  const { default: schema } = await import("../../../../../../../🔨️modules/🛂️manifest/🧬️schema/🔣️.json");
  const { default: fixture } = await import("../../../../../../../🔨️modules/🛂️manifest/🏷️plugin-tags/🧪️tests/🔣️.json");
  const oracle = new Ajv({ strict: true }).compile(schema.$defs.PluginTags);
  const descriptor = JSON.parse(readFileSync(pdf, "utf8"));
  const { APP_CHANNEL_VERSION } = await import("../../../../../../../🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts");
  descriptor.executionProtocol = { appChannelVersion: APP_CHANNEL_VERSION };
  for (const row of [{ tags: ["3d-artifacts"], valid: true }, ...fixture.tagValidation]) {
    expect(oracle(row.tags)).toBe(row.valid);
    const value = { ...descriptor, manifest: { ...descriptor.manifest, tags: row.tags } };
    if (row.valid) expect(() => validateSemanticCatalogDescriptorValue(identity, value)).not.toThrow();
    else expect(() => validateSemanticCatalogDescriptorValue(identity, value)).toThrow();
  }
  expect(() => validateSemanticCatalogDescriptorValue(identity, { ...descriptor, manifest: { ...descriptor.manifest, unrecognized: [] } })).toThrow("unknown fields unrecognized");
});
