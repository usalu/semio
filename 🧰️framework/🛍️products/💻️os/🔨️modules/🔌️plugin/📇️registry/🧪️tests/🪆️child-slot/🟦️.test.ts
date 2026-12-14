import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { validateSemanticCatalogDescriptorValue } from "../../✅️catalog-verification/🧬️descriptor-pair/🟦️.ts";

const file = new URL("../../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json", import.meta.url);
const identity = { pluginId: "stdio-pdf", packageId: "semio:stdio-pdf", role: "plugin", dependsOn: ["stdio"] } as const;

test("descriptor registry admits explicit child roster and rejects malformed rows", () => {
  const descriptor = JSON.parse(readFileSync(file, "utf8"));
  const row = { parentKind: "2d.layout", parentSchema: "fixture.layout@1", appId: "fixture-editor", owner: "", slot: "pages", childKind: "2d.drawing", childSchema: "drawing.document", childDialect: { artifactKind: "s.draw.drawing", standard: "1", subset: "*" } };
  const withSlots = (childSlots: unknown) => ({ ...descriptor, manifest: { ...descriptor.manifest, childSlots } });
  expect(() => validateSemanticCatalogDescriptorValue(identity, descriptor)).not.toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([]))).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([row]))).not.toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([{ ...row, childKind: "" }]))).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([{ ...row, childId: "untrusted" }]))).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([{ ...row, slot: "" }]))).toThrow();
  expect(() => validateSemanticCatalogDescriptorValue(identity, withSlots([row, row]))).toThrow();
});
