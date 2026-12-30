import { test, expect } from "bun:test";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { build } from "vite";
import { playgroundFlowWasmDevStubPlugin } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts";
import fixture from "./flow-packed-e2e.fixture.json" with { type: "json" };
import { flowBrowserPackageManifestV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🌱️bootstrap/🟦️.ts";
import flowSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🕸️wasm/🌐️browser/📦️publication/🧬️schema/🔣️.json" with { type: "json" };

test("the selected Flow product exposes exactly its glue's emitted Wasm URL", async () => {
  expect(flowSchema.definitions.Protocol.const.engineAsset).toBe("flow_core_bg.wasm");
  expect(flowSchema.definitions.Protocol.const.nativeFiles).toContain(flowSchema.definitions.Protocol.const.engineAsset);
  const manifest = flowBrowserPackageManifestV1("1.0.0") as { exports: Record<string, unknown> };
  expect(manifest.exports["./" + flowSchema.definitions.Protocol.const.engineAsset]).toBe("./" + flowSchema.definitions.Protocol.const.engineAsset);
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "flow-url-"));
  const product = join(root, "product"), out = join(root, "out");
  try {
    await mkdir(product);
    await writeFile(join(product, "flow_core_bg.wasm"), Buffer.from(fixture.wasmHex, "hex"));
    await writeFile(join(product, "flow_core.js"), 'export const glueUrl = new URL("./flow_core_bg.wasm", import.meta.url).href;');
    await writeFile(join(root, "entry.js"), 'import {glueUrl} from "@semio-tech/flow-core"; import asset from "@semio-tech/flow-core/flow_core_bg.wasm?url"; export const emitted = new URL(asset, import.meta.url).href; export {glueUrl};');
    const plugin = playgroundFlowWasmDevStubPlugin(process.cwd(), { version: 1, kind: "publication", root: product });
    await build({ root, configFile: false, logLevel: "silent", base: "./", plugins: [plugin as never], build: { outDir: out, assetsInlineLimit: 0, rollupOptions: { input: join(root, "entry.js"), preserveEntrySignatures: "strict", output: { entryFileNames: "entry.mjs", assetFileNames: "assets/[name]-[hash][extname]" } } } });
    const output = await import(pathToFileURL(join(out, "entry.mjs")).href);
    expect(fileURLToPath(output.emitted)).toBe(fileURLToPath(output.glueUrl));
    for (const prefix of ["https://example.test/", "https://example.test/poc/"]) {
      const expected = new URL("assets/" + fileURLToPath(output.emitted).split("/").at(-1), prefix);
      expect(new URL("assets/" + fileURLToPath(output.glueUrl).split("/").at(-1), prefix).href).toBe(expected.href);
    }
    const resolveId = plugin.resolveId as (id: string, importer: string) => unknown;
    expect(() => resolveId("@semio-tech/flow-core/secret.wasm?url", join(root, "entry.js"))).toThrow();
    expect(() => resolveId("@semio-tech/flow-core/flow_core_bg.wasm?raw", join(root, "entry.js"))).toThrow();
    expect(() => resolveId("@semio-tech/flow-core/flow_core_bg.wasm?url&raw", join(root, "entry.js"))).toThrow();
    const source = playgroundFlowWasmDevStubPlugin(process.cwd(), { version: 1, kind: "source", browser: join(root, "browser.js"), host: join(root, "host.js") });
    expect(() => (source.resolveId as (id: string, importer: string) => unknown)("@semio-tech/flow-core/flow_core_bg.wasm?url", join(root, "entry.js"))).toThrow();
  } finally { await rm(root, { recursive: true, force: true }); }
});
