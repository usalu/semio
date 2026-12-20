import { expect, test } from "bun:test";
import Ajv from "ajv";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { trustedBootstrapReadCurrentPointer } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🚚️bootstrap-publication/🔄️rotation-and-current-pointer/🟦️.ts";
import schema from "../../../../../../../🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🧬️schema/🔣️.json" with { type: "json" };

test("the physical current pointer preserves a validated optional source cut", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "ptr-"));
  try {
    const catalog = join(root, "trusted-catalog");
    await mkdir(catalog);
    expect(trustedBootstrapReadCurrentPointer(root)).toBeUndefined();
    const file = join(catalog, "current.json");
    const ajv = new Ajv({ strict: true });
    const definitions = structuredClone(schema);
    delete (definitions as Partial<typeof definitions>).$ref;
    ajv.addSchema(definitions);
    const valid = ajv.compile({ $ref: `${schema.$id}#/$defs/TrustedCatalogCurrentPointerV1` });
    const base = { profileId: "local-sourcing-open-v1", generationId: "1".repeat(64), bundleSha256: "2".repeat(64), publicationRevision: "1" };
    for (const [pointer, accepted] of [
      [base, true],
      [{ ...base, sourceCutDigest: "3".repeat(64) }, true],
      [{ ...base, sourceCutDigest: null }, false],
      [{ ...base, sourceCutDigest: "A".repeat(64) }, false],
      [{ ...base, sourceCutDigest: "3".repeat(64), extra: true }, false],
    ] as const) {
      await writeFile(file, `${JSON.stringify(pointer)}\n`);
      expect(valid(pointer)).toBe(accepted);
      if (accepted) expect(trustedBootstrapReadCurrentPointer(root)?.pointer).toEqual(pointer);
      else expect(() => trustedBootstrapReadCurrentPointer(root)).toThrow();
    }
  } finally {
    await rm(root, { recursive: true });
  }
});
