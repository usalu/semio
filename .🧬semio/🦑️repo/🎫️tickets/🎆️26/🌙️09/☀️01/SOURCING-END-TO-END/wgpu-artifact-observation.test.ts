import { expect, test } from "bun:test";
import { artifactExpectations, verifyArtifactObservations } from "./wgpu-artifact-observation.ts";

const hash = "a".repeat(64), other = "b".repeat(64), base = "http://127.0.0.1:6181/";
const expected = [{ url: "/component.wasm", sha256: hash }, { url: "/renderer.wasm", sha256: other }];
const observed = [{ url: base + "component.wasm", sha256: hash }, { url: base + "renderer.wasm", sha256: other }];
test("requires every uniquely named same-origin artifact to be actually observed with its receipt digest", () => {
  const plan = artifactExpectations(base, expected);
  expect(() => verifyArtifactObservations(plan, observed)).not.toThrow();
  expect(() => verifyArtifactObservations(plan, observed.slice(0, 1))).toThrow();
  expect(() => verifyArtifactObservations(plan, [...observed, { ...observed[0], sha256: other }])).toThrow();
  expect(() => artifactExpectations(base, [...expected, expected[0]])).toThrow();
  expect(() => artifactExpectations(base, [{ url: "http://evil.test/a", sha256: hash }])).toThrow();
  expect(() => artifactExpectations(base, [])).toThrow();
});
