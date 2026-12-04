import { expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
import { pathToFileURL } from "node:url";
import { browserSupportSha256, bundleSha256, requireDescriptorSha256, requireProbedDescriptor, verifyServedSha256 } from "./publication-assets";
import { createHash } from "node:crypto";
import fixture from "./publication-assets.fixture.json" with { type: "json" };

test("the receipt covers both shared dependencies and nested component files", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "publication-assets-"));
  try {
    const vendor = join(root, "vendor");
    const worker = join(root, "worker.js");
    const plugin = join(root, "plugin");
    mkdirSync(vendor);
    mkdirSync(join(plugin, "core"), { recursive: true });
    writeFileSync(join(vendor, "cli.js"), fixture.vendor);
    writeFileSync(worker, fixture.worker);
    writeFileSync(join(plugin, "core", "unit.wasm"), fixture.core);
    writeFileSync(join(plugin, "receipt.json"), "receipt");
    expect(await browserSupportSha256(vendor, worker)).toBe(fixture.supportSha256);
    expect(await bundleSha256(plugin, "receipt.json")).toBe(fixture.bundleSha256);

    writeFileSync(worker, "different worker");
    expect(await browserSupportSha256(vendor, worker)).not.toBe(fixture.supportSha256);
    writeFileSync(worker, fixture.worker);
    writeFileSync(join(vendor, "cli.js"), "different shim");
    expect(await browserSupportSha256(vendor, worker)).not.toBe(fixture.supportSha256);

    writeFileSync(join(plugin, "receipt.json"), "different receipt");
    expect(await bundleSha256(plugin, "receipt.json")).toBe(fixture.bundleSha256);
    writeFileSync(join(plugin, "core", "unit.wasm"), "different core");
    expect(await bundleSha256(plugin, "receipt.json")).not.toBe(fixture.bundleSha256);
  } finally {
    rmSync(root, { recursive: true });
  }
});

test("served publication retries only its local deadline", async () => {
  const counts = new Map<string, number>();
  const server = Bun.serve({ port: 0, fetch: async request => {
    const path = new URL(request.url).pathname;
    const count = (counts.get(path) ?? 0) + 1;
    counts.set(path, count);
    if (path === "/body-retry" && count === 1) return new Response(new ReadableStream({
      start(controller) {
        controller.enqueue(Uint8Array.from([115]));
      },
    }));
    if (path === "/timeout" || path === "/retry" && count === 1) await Bun.sleep(200);
    if (path === "/http") return new Response("error", { status: 503 });
    return new Response(path === "/mismatch" ? "different" : fixture.vendor);
  } });
  const expected = createHash("sha256").update(fixture.vendor).digest("hex");
  const url = (path: string) => new URL(path, server.url);
  try {
    await verifyServedSha256(url("/retry"), expected, 50);
    expect(counts.get("/retry")).toBe(2);
    await verifyServedSha256(url("/body-retry"), expected, 50);
    expect(counts.get("/body-retry")).toBe(2);
    await expect(verifyServedSha256(url("/timeout"), expected, 50)).rejects.toThrow("/timeout");
    expect(counts.get("/timeout")).toBe(3);
    await expect(verifyServedSha256(url("/http"), expected, 50)).rejects.toThrow("503");
    expect(counts.get("/http")).toBe(1);
    await expect(verifyServedSha256(url("/mismatch"), expected, 50)).rejects.toThrow("/mismatch");
    expect(counts.get("/mismatch")).toBe(1);
  } finally {
    server.stop(true);
  }
});

test("publication requires the held descriptor bytes", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "descriptor-pack-"));
  try {
    const descriptor = join(root, "descriptor.semio");
    writeFileSync(descriptor, fixture.descriptor);
    await requireDescriptorSha256(descriptor, fixture.descriptorSha256);
    writeFileSync(descriptor, fixture.descriptor + " ");
    await expect(requireDescriptorSha256(descriptor, fixture.descriptorSha256)).rejects.toThrow("Descriptor hash mismatch");
  } finally {
    rmSync(root, { recursive: true });
  }
});

test("a rejected browser descriptor retains its exact pack, JSON and source identity", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "descriptor-rejected-"));
  try {
    const canonical = join(root, "descriptor.semio");
    writeFileSync(canonical, fixture.descriptor);
    const diagnostics = join(root, "rejected");
    const pack = new TextEncoder().encode(fixture.descriptor + " ");
    const json = '{"packageId":"semio:process"}';
    const identity = { sourceDigest: "sha256:frozen", rawWasmSha256: fixture.bundleSha256, wasmSha256: fixture.bundleSha256 };
    const candidateSha256 = fixture.rejectedDescriptorSha256;

    expect(await requireProbedDescriptor(canonical, { pack: pack.slice(0, -1), json }, identity, diagnostics)).toBe(fixture.descriptorSha256);
    expect(() => readFileSync(join(diagnostics, "descriptor.semio"))).toThrow("ENOENT");

    await expect(requireProbedDescriptor(canonical, { pack, json }, identity, diagnostics)).rejects.toThrow("Descriptor hash mismatch");
    expect(readFileSync(join(diagnostics, "descriptor.semio"))).toEqual(Buffer.from(pack));
    expect(readFileSync(join(diagnostics, "descriptor.json"), "utf8")).toBe(json);
    expect(JSON.parse(readFileSync(join(diagnostics, "identity.json"), "utf8"))).toEqual({
      ...identity, canonicalSha256: fixture.descriptorSha256, candidateSha256,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});

test("the served hash never materializes the entire HTTP body", async () => {
  const { chunks, sha256 } = fixture.streamedResponse;
  const server = Bun.serve({ port: 0, fetch: () => new Response(new ReadableStream({
    async start(controller) {
      for (const chunk of chunks) {
        controller.enqueue(Uint8Array.from(chunk));
        await Bun.sleep(1);
      }
      controller.close();
    },
  })) });
  const eager = spyOn(Response.prototype, "arrayBuffer").mockRejectedValue(new Error("Whole response buffer"));
  try {
    await verifyServedSha256(server.url, sha256);
    expect(eager).not.toHaveBeenCalled();
  } finally {
    eager.mockRestore();
    server.stop(true);
  }
});

test("the Node descriptor probe compiles the core from a file stream", async () => {
  const descriptor = resolve(import.meta.dir, "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🛂️descriptor/🟦️.ts");
  const { ACTOR_COMPONENT_EXPORTS, PLUGIN_DESCRIPTOR_PROBE_SOURCE } = await import(pathToFileURL(descriptor).href);
  const generated = join(import.meta.dir, "🗑️generated");
  mkdirSync(generated, { recursive: true });
  const root = mkdtempSync(join(generated, "descriptor-stream-"));
  try {
    writeFileSync(join(root, "package.json"), '{"type":"module"}');
    writeFileSync(join(root, "core.wasm"), Buffer.from(fixture.wasmProbe.coreHex, "hex"));
    writeFileSync(join(root, "🟨️.js"), "export const createActorHost = () => ({});");
    const entry = join(root, "fixture.mjs");
    writeFileSync(entry, `
      WebAssembly.compile = () => { throw Error("Whole module buffer"); };
      export const wasiImports = {};
      export async function instantiate(compile) {
        const module = await compile("core.wasm");
        if (!(module instanceof WebAssembly.Module)) throw Error("Missing compiled module");
        const component = Object.fromEntries(Object.entries(${JSON.stringify(ACTOR_COMPONENT_EXPORTS)}).map(([name, methods]) =>
          [name, Object.fromEntries(methods.map(method => [method, () => undefined]))]));
        component.describe.describe = () => new Uint8Array(${JSON.stringify(fixture.wasmProbe.descriptor)});
        return component;
      }
    `);
    const args = ["--experimental-wasm-jspi", "--input-type=module", "--eval", PLUGIN_DESCRIPTOR_PROBE_SOURCE, entry];
    const result = spawnSync("node", args, { encoding: "utf8", maxBuffer: 1 << 20, timeout: 20_000 });
    if (result.status !== 0) throw new Error(result.error?.message ?? result.stderr);
    expect(result.stdout).toBe(fixture.wasmProbe.descriptorBase64);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}, 30_000);
