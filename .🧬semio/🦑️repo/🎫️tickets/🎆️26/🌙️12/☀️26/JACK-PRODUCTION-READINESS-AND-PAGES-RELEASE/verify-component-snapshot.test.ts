import { test, expect } from "bun:test";
import { componentSourcesV1, componentSourceVerdictV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { requireComponentBinding, requirePinnedComponentSources, releaseComponentPins } from "./verify-component-snapshot.ts";

test("component rows bind separately from the snapshot digest", () => {
  const sources = componentSourcesV1([["source.rs", "a".repeat(64)]]);
  const receipt = {schema:"semio.plugin.component-receipt/v1",pluginId:"trinity",packageId:"semio:trinity",profile:"release",target:"wasm32-wasip2",sourceTreeDigest:sources.sourceTreeDigest,wasmSha256:"b".repeat(64),wasmBytes:10} as Parameters<typeof requireComponentBinding>[0];
  const snapshotDigest = "c".repeat(64);
  expect(snapshotDigest).not.toBe(sources.sourceTreeDigest);
  expect(() => requireComponentBinding(receipt,sources,"b".repeat(64),10)).not.toThrow();
  expect(() => requireComponentBinding({...receipt,sourceTreeDigest:snapshotDigest},sources,"b".repeat(64),10)).toThrow();
  expect(componentSourceVerdictV1(receipt.sourceTreeDigest,sources,()=>"d".repeat(64)).kind).toBe("stale");
  expect(componentSourceVerdictV1(receipt.sourceTreeDigest,sources,()=>"a".repeat(64)).kind).toBe("current");
  expect(() => requirePinnedComponentSources(sources,[{path:"source.rs",sha256:"a".repeat(64)}])).not.toThrow();
  expect(() => requirePinnedComponentSources(sources,[{path:"missing.rs",sha256:"a".repeat(64)}])).toThrow("missing.rs");
  expect(() => requirePinnedComponentSources(sources,[{path:"source.rs",sha256:"d".repeat(64)}])).toThrow("source.rs");
});

test("fresh descriptor custody requires the reconciled cancellation owners", () => {
  const values = ["4880ac17944104ff4cf1549337f5f84093eb86a7d152f3763f19473761eef650", "c951e4cf61a6ee18c4c846b03b51398b9d2c84c02331ba98498618f6043c79ed"];
  const ingress = ["514d7c1d6c6dab1979d286a7daeb8501f5005c83110e19c9c1f9fee1d8938971", "517688bb62d4032de798fa95f364b7ee9427418bd5c6c0f917c111dcc68be950"];
  expect(releaseComponentPins.map(row=>row.sha256)).toEqual([...ingress, ...values]);
  const rows = releaseComponentPins.map(row=>[row.path,row.sha256] as const);
  expect(() => requirePinnedComponentSources(componentSourcesV1(rows),releaseComponentPins)).not.toThrow();
  const old = componentSourcesV1(rows.map(([path,sha], i)=>[path,i===2?"2499dde9d9a10904a1e7bc32d250de5e2975c1710f0b0b04f3d5faffee13896d":sha] as const));
  expect(() => requirePinnedComponentSources(old,releaseComponentPins)).toThrow(releaseComponentPins[2].path);
});
