import { expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import fixture from "./candidate-components.json" with { type: "json" };
import { admitCandidateComponents, candidateModuleUrl, watchCandidateNoteRequestsV1 } from "./candidate-components.ts";

test("component admission stays in the pinned release and refuses missing or mismatched identities", async () => {
  const origin = new URL("https://pages.example/");
  const release = "fixture-release";
  const files = new Map(fixture.components.map((component) => [decodeURIComponent(new URL(candidateModuleUrl(origin, release, component)).pathname).slice(1), "fixture"]));
  const seen: string[] = [];
  const admitted = await admitCandidateComponents(origin, release, files, async (id, url) => {
    seen.push(id);
    expect(new URL(url).pathname.startsWith("/r/fixture-release/")).toBe(true);
    return { packageId: "semio:" + id, manifest: { pluginId: id } };
  });
  expect(seen).toEqual(fixture.components.map((row) => row.pluginId));
  expect(admitted).toEqual(seen);
  expect(new URL(candidateModuleUrl(origin, release, fixture.components[0]!)).pathname).toContain("fixture-release");
  await expect(admitCandidateComponents(origin, release, files, async (id) => { if (id === "note") throw new Error("missing"); return { packageId: "semio:" + id, manifest: { pluginId: id } }; })).rejects.toThrow("missing");
  await expect(admitCandidateComponents(origin, release, files, async (id) => ({ packageId: "semio:wrong", manifest: { pluginId: id } }))).rejects.toThrow("identity mismatch");
});

import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { serveFlowSiteV1 } from "./site/serve.ts";
import { encodeComponentReceiptV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import receipts from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };

test("real descriptor admission uses only receipt-pinned release files", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "candidate-components-"));
  const files = new Map<string, string>();
  const put = async (path: string, value: string) => {
    await mkdir(join(root, path, ".."), { recursive: true });
    await writeFile(join(root, path), value);
    files.set(path, createHash("sha256").update(value).digest("hex"));
  };
  const release = "fixture-release";
  try {
    await put("404.html", "missing");
    for (const component of fixture.components) {
      const module = new URL(candidateModuleUrl(new URL("https://example.test/"), release, component));
      const directory = decodeURIComponent(module.pathname.slice(1, module.pathname.lastIndexOf("/")));
      await put(decodeURIComponent(module.pathname).slice(1), "export {};");
      await put(directory + "/🔣️.json", JSON.stringify({ manifest: { pluginId: component.pluginId, apps: [] }, packageId: component.packageId }));
      await put(directory + "/🧾️receipt.json", encodeComponentReceiptV1({ ...receipts.receipts[0]!.value, pluginId: component.pluginId, packageId: component.packageId } as never));
    }
    const run = async (denied?: string) => {
      const allowed = new Map(files);
      if (denied) allowed.delete(denied);
      const server = await serveFlowSiteV1(root, 0, allowed);
      try { return await admitCandidateComponents(server.origin, release, allowed); } finally { await server.close(); }
    };
    expect(await run()).toEqual(fixture.components.map((component) => component.pluginId));
    const names = [...files.keys()];
    await expect(run(names.find((path) => path.includes("🗒️note/") && path.endsWith("🔣️.json"))!)).rejects.toThrow();
    await expect(run(names.find((path) => path.includes("🗒️note/") && path.endsWith("🧾️receipt.json"))!)).rejects.toThrow();
    const noteBridge = names.find((path) => path.includes("🗒️note/") && path.endsWith("🌉️bridge.js"))!;
    await expect(run(noteBridge)).rejects.toThrow("candidate component bridge missing: note");
  } finally { await rm(root, { recursive: true, force: true }); }
});

test("Note traffic keeps started, encoded, worker and failed observations scoped to the pinned release", async () => {
  const origin = new URL("https://pages.example/");
  const release = "fixture-release";
  const note = fixture.components.find((component) => component.pluginId === "note")!;
  const bridge = new URL(candidateModuleUrl(origin, release, note));
  const observer = new EventEmitter();
  const snapshot = watchCandidateNoteRequestsV1(observer as unknown as Parameters<typeof watchCandidateNoteRequestsV1>[0], origin, release);
  const simulate = (path: string, method: string, encoded: number, fromWorker: boolean) => ({
    url: () => new URL(path, bridge).href,
    method: () => method,
    serviceWorker: () => fromWorker ? {} : null,
    sizes: async () => ({ responseBodySize: encoded }),
    response: async () => ({ fromServiceWorker: () => false, status: () => 200 }),
  });
  const requests = fixture.noteTraffic.map(({ path, method, encodedBodyBytes, fromWorker }) => simulate(path, method, encodedBodyBytes ?? 0, fromWorker));
  for (const request of requests) observer.emit("request", request);
  expect((await snapshot()).length).toBe(fixture.noteTraffic.filter((row) => row.recorded).length);
  expect((await snapshot()).every((row) => row.state === "pending")).toBe(true);
  for (const [index, row] of fixture.noteTraffic.entries()) observer.emit(row.failure ? "requestfailed" : "requestfinished", requests[index]);
  const observed = await snapshot();
  expect(observed.map(({ state, encodedBodyBytes, fromWorker }) => ({ state, encodedBodyBytes, fromWorker }))).toEqual(fixture.noteTraffic.filter((row) => row.recorded).map((row) => ({ state: row.failure ? "failed" : "finished", encodedBodyBytes: row.encodedBodyBytes, fromWorker: row.fromWorker })));
  expect(observed[0]?.asset).toContain(".core.wasm.gz.000");
});
