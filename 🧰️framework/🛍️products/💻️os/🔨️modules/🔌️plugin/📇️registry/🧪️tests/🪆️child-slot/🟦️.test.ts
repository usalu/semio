import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { validateSemanticCatalogDescriptorValue } from "../../✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const file = new URL("../../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json", import.meta.url);
const identity = { pluginId: "stdio-pdf", packageId: "semio:stdio-pdf", role: "plugin", dependsOn: ["stdio"] } as const;

test("descriptor registry admits explicit child roster and rejects malformed rows", () => {
  const descriptor = JSON.parse(readFileSync(file, "utf8"));
  const corpus = JSON.parse(readFileSync(new URL("../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🪆️child-slot.json", import.meta.url), "utf8"));
  const row = corpus.row;
  const withSlots = (childSlots: unknown) => ({ ...descriptor, manifest: { ...descriptor.manifest, childSlots } });
  expect(() => validateSemanticCatalogDescriptorValue(identity, descriptor)).not.toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([]))).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([row]))).not.toThrow();
  for (const refused of corpus.rejected) expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([{ ...row, ...refused.set }])), refused.case).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([row, row]))).toThrow();
});
