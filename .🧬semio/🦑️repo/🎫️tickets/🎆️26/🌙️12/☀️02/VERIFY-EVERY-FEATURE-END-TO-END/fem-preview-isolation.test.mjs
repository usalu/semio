import { createHash, randomUUID } from "node:crypto";
import { mkdir, stat } from "node:fs/promises";
import { basename, join } from "node:path";
import { expect, test } from "bun:test";
import { fileURLToPath } from "node:url";
import fixture from "./wfc-exact-input-fixture.json";

const preview = fileURLToPath(new URL("./fem-preview.ts", import.meta.url));

test("FEM staging refuses a descriptor proof for different component bytes", async () => {
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  const directory = join(generated, "fem-mismatch-" + randomUUID());
  await mkdir(directory);
  const raw = join(directory, "component.wasm");
  const proof = Object.fromEntries(["component", "pack", "json"].map(field =>
    [field, createHash("sha256").update(fixture[field]).digest("hex")]));
  await Promise.all([
    Bun.write(raw, fixture.component + " changed"),
    Bun.write(join(directory, "🛂️.descriptor.semio"), fixture.pack),
    Bun.write(join(directory, "🔣️.json"), fixture.json),
    Bun.write(join(directory, "component-input.json"), JSON.stringify(proof)),
  ]);
  const storage = basename(directory) + "-stage";
  const child = Bun.spawn([process.execPath, preview, "stage", raw, basename(directory)], {
    stdout: "ignore",
    stderr: "pipe",
    env: { ...process.env, FEM_PREVIEW_STORAGE: storage },
  });
  const [status, error] = await Promise.all([child.exited, new Response(child.stderr).text()]);
  expect(status).toBe(1);
  expect(error).toContain("Descriptor proof identifies a different component");
  await expect(stat(join(generated, storage))).rejects.toMatchObject({ code: "ENOENT" });
}, 25000);

async function exercisePreview(completed, corrupted = false) {
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  const storage = "fem-isolation-" + randomUUID();
  const module = join(generated, storage, "🏗️fem");
  await mkdir(module, { recursive: true });
  const core = "semio_hub_fem_component.core.wasm";
  const pack = "🛂️.descriptor.semio";
  const coreBytes = "local FEM core";
  const packBytes = "verified FEM descriptor";
  const vendor = join(generated, storage, "🪞️vendor", "🤝️bytecode-alliance", "🪟️preview2-shim");
  const shimBytes = "export const localShim = true;";
  await mkdir(vendor, { recursive: true });
  const stage = { wasmSha256: "0".repeat(64), wasmBytes: 25 };
  await Promise.all([
    Bun.write(join(module, core), coreBytes),
    Bun.write(join(module, pack), packBytes),
    Bun.write(join(vendor, "cli.js"), shimBytes),
    Bun.write(join(generated, storage, "local-build.json"), JSON.stringify(completed ? {
      ...stage,
      descriptorSha256: createHash("sha256").update(packBytes).digest("hex"),
      coreSha256: createHash("sha256").update(coreBytes).digest("hex"),
    } : stage)),
  ]);
  if (corrupted) await Bun.write(join(module, core), "changed FEM core");
  const ready = completed && !corrupted;
  const upstream = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("upstream") });
  const reservation = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response() });
  const port = reservation.port;
  await reservation.stop(true);
  const child = Bun.spawn([process.execPath, preview, "serve", String(upstream.port), String(port)], {
    stdout: "ignore",
    stderr: "inherit",
    env: { ...process.env, FEM_PREVIEW_STORAGE: storage, FEM_PREVIEW_MANAGED_PLUGIN: "0" },
  });
  try {
    const origin = "http://127.0.0.1:" + port;
    const deadline = performance.now() + 20000;
    let response;
    while (performance.now() < deadline && child.exitCode === null) {
      response = await fetch(origin, { signal: AbortSignal.timeout(1000) }).catch(() => undefined);
      if (response?.ok) break;
      await Bun.sleep(100);
    }
    expect(await response?.text()).toBe("upstream");
    const root = "/🔌️plugin-modules/🏗️fem/";
    const file = root + core;
    const shimUrl = new URL("../🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/cli.js", origin + root);
    const servedShim = await fetch(shimUrl);
    expect(servedShim.status).toBe(ready ? 200 : 404);
    if (ready) {
      expect(servedShim.headers.get("content-type")).toBe("text/javascript");
      expect(await servedShim.text()).toBe(shimBytes);
    }
    expect((await fetch(new URL("missing.js", shimUrl))).status).toBe(404);
    expect((await fetch("http://127.0.0.1:" + upstream.port + file)).status).toBe(200);
    const servedCore = await fetch(origin + file);
    const servedPack = await fetch(origin + root + pack);
    expect(servedCore.status).toBe(ready ? 200 : 404);
    expect(servedPack.status).toBe(ready ? 200 : 404);
    if (ready) {
      expect(servedCore.headers.get("content-type")).toBe("application/wasm");
      expect(await servedCore.text()).toBe(coreBytes);
      expect(await servedPack.text()).toBe(packBytes);
    }
    expect((await fetch(origin + root + "semio_hub_fem_component.core2.wasm")).status).toBe(404);
    expect((await fetch(origin + root + "🧾️receipt.json")).status).toBe(404);
  } finally {
    if (child.exitCode === null) child.kill();
    await child.exited;
    await upstream.stop(true);
  }
}

test("the FEM proxy withholds a partial stage and its missing files", () => exercisePreview(false), 25000);
test("the FEM proxy serves a completed local stage without an issued receipt", () => exercisePreview(true), 25000);
test("the FEM proxy withholds a completed stage if its component core was replaced", () => exercisePreview(true, true), 25000);
