import { expect, test } from "bun:test";
import { parseOriginalTextDraftV1 as publicParser } from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/🌐️browser-bundle/🎯️action-handoff/🟦️.ts";
import { parseOriginalTextDraftV1 as ownerParser } from "../../../../../../../🧰️framework/🔨️modules/🌐️browser-bundle/🎯️action-handoff/original-media.ts";

test("the public action handoff exposes its exact original draft parser", () => {
  expect(publicParser).toBe(ownerParser);
  const revision = "0".repeat(15) + "3" + "0".repeat(48), source = { kind: "text-draft", publicationRevision: "3", destinationDigest: "a".repeat(64) };
  expect(publicParser(source, revision)).toEqual(source);
  expect(() => publicParser({ ...source, publicationRevision: "4" }, revision)).toThrow();
});
