import { expect, test } from "vitest";
import { createWgpuLinkedReadsV1, offerWgpuLinkedRead } from "./🟦️.ts";
import { registerLinkedArtifactSource } from "../../../../🧱️elements/🔌️PluginRuntime/🛰️runtime-singletons/linked-read-effect.ts";

test("wgpu owns and retires each instance's linked requests", async () => {
  let aborted = false, delivered = 0, reads = 0;
  const release = registerLinkedArtifactSource({ read: (_, signal) => new Promise((_resolve, reject) => {
    reads++;
    signal.addEventListener("abort", () => { aborted = true; reject(new Error("cancelled")); });
  }) });
  const owner = createWgpuLinkedReadsV1("energy", { capture: () => ({ complete: async () => { delivered++; } }), publish: () => {}, report: () => {} });
  const wire = new TextEncoder().encode(JSON.stringify({ target: { artifactId: "weather", dialect: { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" } }, pin: { kind: "head" }, role: "weather" }));
  try {
    owner.admit(7, "energy", "editor");
    expect(offerWgpuLinkedRead(8, { tag: "link-resolve", val: { req: 1n, link: wire } })).toBe(true);
    expect(offerWgpuLinkedRead(7, { tag: "link-resolve", val: { req: 1n, link: wire } })).toBe(true);
    await new Promise(resolve => setTimeout(resolve, 20));
    owner.retire(7);
    await new Promise(resolve => setTimeout(resolve, 20));
    expect(aborted).toBe(true);
    expect(delivered).toBe(0);
    expect(offerWgpuLinkedRead(7, { tag: "link-resolve", val: { req: 2n, link: wire } })).toBe(true);
    await new Promise(resolve => setTimeout(resolve, 20));
    expect(reads).toBe(1);
  } finally { owner.retire(7); release(); }
});

test("a completion that finishes after retirement does not publish", async () => {
  const releaseSource = registerLinkedArtifactSource({ read: async () => new Uint8Array([1]) });
  let release!: () => void, entered!: () => void;
  const started = new Promise<void>(resolve => { entered = resolve; });
  let published = false;
  const owner = createWgpuLinkedReadsV1("energy", { capture: () => ({ complete: async () => { entered(); await new Promise<void>(resolve => { release = resolve; }); } }), publish: () => { published = true; }, report: () => {} });
  const wire = new TextEncoder().encode(JSON.stringify({ target: { artifactId: "weather", dialect: { artifactKind: "s.stdio.epw", standard: "energyplus", subset: "*" } }, pin: { kind: "head" }, role: "weather" }));
  try {
    owner.admit(7, "energy", "editor");
    offerWgpuLinkedRead(7, { tag: "link-resolve", val: { req: 1n, link: wire } });
    await started;
    owner.retire(7);
    release();
    await new Promise(resolve => setTimeout(resolve, 20));
    expect(published).toBe(false);
  } finally { owner.retire(7); releaseSource(); }
});
