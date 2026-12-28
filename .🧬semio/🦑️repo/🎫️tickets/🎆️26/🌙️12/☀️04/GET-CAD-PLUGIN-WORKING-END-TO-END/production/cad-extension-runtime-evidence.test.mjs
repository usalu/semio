import { expect, test } from "bun:test";
import { cadExtensionActivationRoutes } from "./cad-extension-runtime-evidence.mjs";
import fixture from "./fixtures/extension-activation-responses.json";

test("records exact released module responses independently of later manual probes", () => {
  const { origin, release, extension, automatic, probes } = fixture;
  const responses = [...automatic];
  const beforeProbes = cadExtensionActivationRoutes(responses, origin, release, extension);
  responses.push(...probes);
  const withProbes = cadExtensionActivationRoutes(responses, origin, release, extension);
  expect(beforeProbes.map(path => path.split("/").at(-1))).toEqual(fixture.expectedAutomaticFiles);
  expect(withProbes.map(path => path.split("/").at(-1))).toEqual(fixture.expectedFilesWithProbes);
});
