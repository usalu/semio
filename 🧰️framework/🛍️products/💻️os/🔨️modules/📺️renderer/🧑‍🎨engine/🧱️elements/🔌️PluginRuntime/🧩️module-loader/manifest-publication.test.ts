import { expect, it } from "vitest";
import withdrawals from "./manifest-withdrawal.cases.json";
import { ActivationRegistry, type ActivationManifestEntry, type ActivationRegistryOptions } from "@semio-tech/framework";
import { captureManifestPublicationBatchV1, createManifestPublication } from "./manifest-publication.ts";

function registry(): ActivationRegistry {
  return new ActivationRegistry({ shardClient: {} as ActivationRegistryOptions["shardClient"], defaultBudget: { fuel: 1, wallMs: 1, memoryBytes: 1, uiNodes: 1, mailboxLen: 1, maxEffects: 1, maxPatchBytes: 1, maxFrames: 1 }, maxResidentActors: 1 });
}
function entry(pluginId: string, version: string): ActivationManifestEntry { return { pluginId, moduleUrl: version, caps: [] }; }

it("publishes a prepared batch and retains identity-scoped disposal", () => {
  const root = registry(), a1 = entry("a", "a1"), b1 = entry("b", "b1"), a2 = entry("a", "a2"), b2 = entry("b", "b2");
  const releaseA = root.registerManifest(a1), releaseB = root.registerManifest(b1);
  const a = createManifestPublication(root, a2), b = createManifestPublication(root, b2);
  const batch = captureManifestPublicationBatchV1([a, b]);
  expect(a.published()).toBe(false); expect(root.manifestFor("a")).toBe(a1);
  batch.publish(); expect(a.published()).toBe(true); expect(b.published()).toBe(true);
  expect(root.manifestFor("a")).toBe(a2); expect(root.manifestFor("b")).toBe(b2);
  releaseA(); releaseB(); expect(root.manifestFor("a")).toBe(a2); expect(root.manifestFor("b")).toBe(b2);
  a.beginDispose(); a.release(); expect(root.manifestFor("a")).toBeUndefined(); expect(root.manifestFor("b")).toBe(b2);
  b.beginDispose(); b.release(); expect(root.manifestFor("b")).toBeUndefined(); expect(() => batch.publish()).toThrow();
});

it("refuses an entire batch when a predecessor or staged owner changes", () => {
  const root = registry(), firstA = entry("a", "a1"), firstB = entry("b", "b1"), replacement = entry("b", "other");
  root.registerManifest(firstA); root.registerManifest(firstB);
  const a = createManifestPublication(root, entry("a", "a2")), b = createManifestPublication(root, entry("b", "b2"));
  const stale = captureManifestPublicationBatchV1([a, b]); root.registerManifest(replacement);
  expect(() => stale.publish()).toThrow(); expect(root.manifestFor("a")).toBe(firstA); expect(root.manifestFor("b")).toBe(replacement);
  const closed = captureManifestPublicationBatchV1([a, b]); b.beginDispose(); b.release();
  expect(() => closed.publish()).toThrow(); expect(root.manifestFor("a")).toBe(firstA); expect(root.manifestFor("b")).toBe(replacement);
  expect(() => captureManifestPublicationBatchV1([a, a])).toThrow();
  expect(() => captureManifestPublicationBatchV1([a, createManifestPublication(registry(), entry("c", "c2"))])).toThrow();
});

it("binds a batch to the exact predecessor owner even if the registry already changed", () => {
  const root = registry(), old = createManifestPublication(root, entry("a", "old"));
  old.publish(); const external = entry("a", "external"); root.registerManifest(external);
  const next = createManifestPublication(root, entry("a", "next"));
  const batch = captureManifestPublicationBatchV1([next], [old]);
  expect(() => batch.publish()).toThrow(); expect(root.manifestFor("a")).toBe(external);
});

it("captures singleton predecessor only when it publishes", () => {
  const root = registry(), old = entry("a", "old"), later = entry("a", "later"), next = entry("a", "next");
  root.registerManifest(old); const staged = createManifestPublication(root, next); root.registerManifest(later);
  staged.publish(); expect(root.manifestFor("a")).toBe(next); expect(staged.published()).toBe(true);
  staged.beginDispose(); expect(staged.published()).toBe(false); staged.release(); expect(root.manifestFor("a")).toBeUndefined();
  expect(() => staged.publish()).toThrow();
});

it.each(withdrawals)("publishes atomically when $name", ({ withdraw, changed, publish }) => {
  const root = registry();
  const a = createManifestPublication(root, entry("a", "a1"));
  const b = createManifestPublication(root, entry("b", "b1"));
  a.publish();
  b.publish();
  const replacement = createManifestPublication(root, entry("a", "a2"));
  const batch = captureManifestPublicationBatchV1([replacement], [a], withdraw.map(id => id === "a" ? a : b));
  if (changed) root.registerManifest(entry(changed, "b2"));
  if (publish) batch.publish();
  else expect(() => batch.publish()).toThrow();
  expect(replacement.published()).toBe(publish);
  expect(a.published()).toBe(!publish);
  expect(root.manifestFor("b")?.moduleUrl).toBe(publish ? undefined : changed ? "b2" : "b1");
});
