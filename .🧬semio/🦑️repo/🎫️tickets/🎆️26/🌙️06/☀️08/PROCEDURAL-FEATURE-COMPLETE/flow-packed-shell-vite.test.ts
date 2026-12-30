import { test, expect } from "bun:test";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { build } from "vite";
import { playgroundFlowWasmDevStubPlugin } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts";
import fixture from "./flow-packed-e2e.fixture.json" with { type: "json" };

test("the actual packed shell resolves the selected Flow URL through Vite", async () => {
  const generated = join(import.meta.dirname, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const root = await mkdtemp(join(generated, "flow-shell-")), product = join(root, "product"), out = join(root, "out");
  const entry = join(process.cwd(), "🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/🐢️deferred/⚛️packed-shell.tsx");
  try {
    await mkdir(product);
    await writeFile(join(product, "flow_core_bg.wasm"), Buffer.from(fixture.wasmHex, "hex"));
    const mocks = new Map([
      ["@semio-tech/framework-os-dev/host-ports", "host"],
      ["@semio-tech/framework-plugin/browser-bundle/distribution/packed-loader", "loader"],
      ["../../../⚛️play-shell.tsx", "shell"],
    ]);
    await build({ root, configFile: false, logLevel: "silent", base: "./", plugins: [playgroundFlowWasmDevStubPlugin(process.cwd(), {version: 1, kind: "publication", root: product}) as never, { name: "fixture-ports", enforce: "pre", resolveId(id) { const found = mocks.get(id); if (found) return "\0" + found; }, load(id) { if (id === "\0host") return "export const createFrameworkOsHostPortsV1=()=>({wasmBindings:{}})"; if (id === "\0loader") return "export const packedLoadScopeV1=()=>\"scope\", watchPackedLoadsV1=()=>{}, PACKED_LOADER_POLICY_V1={}, createPackedCoreLoaderV1=()=>({load:()=>null,close:()=>{}})"; if (id === "\0shell") return "export const PlayShell=()=>null"; } }], build: { outDir: out, assetsInlineLimit: 0, rollupOptions: { input: entry, preserveEntrySignatures: "strict", output: { entryFileNames: "shell.mjs", assetFileNames: "assets/[name]-[hash][extname]" }, external: id => id === "react/jsx-runtime" || id === "react" } } });
    const assets = await readdir(join(out, "assets"));
    const wasm = assets.filter(name => /^flow_core_bg-[\w-]+\.wasm$/u.test(name));
    expect(wasm).toHaveLength(1);
    expect(await readFile(join(out, "assets", wasm[0]!))).toEqual(Buffer.from(fixture.wasmHex, "hex"));
    expect(await readFile(join(out, "shell.mjs"), "utf8")).toContain(wasm[0]!);
  } finally { await rm(root, { recursive: true, force: true }); }
});
