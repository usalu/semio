import { expect, test } from "bun:test";
import { architectBrowserDescriptorRunV1, architectBrowserReleaseReportV1, requireArchitectBrowserReleaseBindingV1 } from "./browser-describe-receipt.ts";
import fixture from "./browser-describe-receipt.json" with { type: "json" };

test("only an owned Architect release-browser description can reach the publisher", () => {
  for (const row of fixture) expect(architectBrowserDescriptorRunV1(row.command), row.command).toBe(row.admitted);
});

test("only one completed release report identifies the build", () => {
  const report = "/compiler/runs/build/r/report.md";
  const line = `components describe: 1 component(s) described from release bytes; report ${report}`;
  const capacityAttempt = "[native-build] 361 unit(s), 0 component(s) staged, 1 failure(s); report /compiler/runs/first/r/report.md";
  expect(architectBrowserReleaseReportV1(`progress\n${line}\n`)).toBe(report);
  expect(architectBrowserReleaseReportV1(`${capacityAttempt}\n${line}\n`)).toBe(report);
  for (const text of [line.replace("release", "prototype"), line.replace("1 component", "2 component"), `${line}\n${line}`, capacityAttempt, ""]) {
    expect(() => architectBrowserReleaseReportV1(text)).toThrow();
  }
});

test("publication binds the live pair to the exact reported component closure", () => {
  const source = "a".repeat(64), root = "b".repeat(64), descriptor = "c".repeat(64);
  const component = { root, sourceTreeDigest: source };
  const observations = { pass: { components: { "semio-hub-architect-component": component } } };
  const receipt = { profile: "release", sourceTreeDigest: source, provenanceSha256: root, semanticDescriptorSha256: descriptor };
  const module = { pluginId: "architect", receipt };
  const verify = (leaves: unknown, modules: unknown) => requireArchitectBrowserReleaseBindingV1(leaves, { modules }, descriptor);
  expect(() => verify(observations, [module])).not.toThrow();
  for (const replacement of [
    { ...receipt, profile: "prototype" },
    { ...receipt, sourceTreeDigest: "d".repeat(64) },
    { ...receipt, provenanceSha256: "d".repeat(64) },
    { ...receipt, semanticDescriptorSha256: "d".repeat(64) },
  ]) expect(() => verify(observations, [{ ...module, receipt: replacement }])).toThrow();
  expect(() => verify(observations, [module, module])).toThrow();
  expect(() => verify({}, [module])).toThrow();
  expect(() => verify({ ...observations, second: observations.pass }, [module])).toThrow();
});
