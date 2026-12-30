import { expect, test } from "bun:test";
import Ajv from "ajv";
import { createHash } from "node:crypto";
import { requireNormsReleaseStampV1 } from "../🔨️modules/📦️assembly/🔏️stamp/🟦️.ts";
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import publication from "./🧫️fixtures/publication.json" with { type: "json" };

test("admits only a managed bundle stamped with this cut and projection", () => {
  const projection = { entries: [{ pluginId: "norm" }], playgrounds: [{ variant: "din4108" }] };
  const release = { sourceCutDigest: "a".repeat(64), catalogOutputsDigest: "b".repeat(64), browserOutputsDigest: "c".repeat(64), projection };
  const stamp = { version: 1, sourceCutDigest: release.sourceCutDigest, catalogOutputsDigest: release.catalogOutputsDigest, browserOutputsDigest: release.browserOutputsDigest, projectionSha256: createHash("sha256").update(`${JSON.stringify(projection)}\n`).digest("hex") };
  expect(new Ajv().compile(schema.definitions.ReleaseStamp)(stamp)).toBe(true);
  expect(() => requireNormsReleaseStampV1(stamp, release)).not.toThrow();
  for (const { field, digestCharacter, reason } of publication.stampCases) expect(() => requireNormsReleaseStampV1({ ...stamp, [field]: digestCharacter.repeat(64) }, release)).toThrow(reason);
  expect(() => requireNormsReleaseStampV1({ ...stamp, extra: true }, release)).toThrow("complete Norms bundle release stamp");
});
