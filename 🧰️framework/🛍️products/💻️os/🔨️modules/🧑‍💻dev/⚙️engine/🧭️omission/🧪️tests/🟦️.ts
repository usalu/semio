import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "bun:test";
import { rollup } from "rollup";
import { build } from "vite";
import { distributionArtifactInputsV1 } from "../../../🚚️distribution/🧩️engines/🟦️.ts";
import { flowBrowserPackageRequestV1 } from "../../../../🌊️flow/🕸️wasm/🌐️browser/📦️publication/📋️contract/🟦️.ts";
import { playgroundFlowWasmDevStubPlugin } from "../../../../../../../🔨️modules/🖱️ui/🎨️styling/🏗️builder/🌐️vite/🪝️playground-stubs/🟦️.ts";
import { declaredEnginesV1, omittedEngineMessageV1, omittedEnginesV1, selectedEngineDeliveryV1, OPTIONAL_ENGINES_V1 } from "../🟦️.ts";
import { omittedEnginesVitePluginV1 } from "../🌐️vite/🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("a declaration leaves out every optional engine it does not name", () => {
  for (const row of fixture.declarations) {
    if (row.omitted === null) assert.throws(() => omittedEnginesV1(row.engines!), row.id);
    else assert.deepEqual(omittedEnginesV1(row.engines ?? undefined, Boolean(Reflect.get(row, "allowGraphOmission"))), row.omitted, row.id);
  }
});

test("only the packages of omitted engines are replaced", () => {
  const plugin = omittedEnginesVitePluginV1(omittedEnginesV1(["surface", "graph"])) as unknown as { resolveId: (id: string) => string | undefined };
  for (const row of fixture.imports) assert.equal(plugin.resolveId(row.id)?.split(":")[1], row.engine ?? undefined, row.id);
});

test("the engine loaders of the host drop omitted engines and refuse them by name under rollup", async () => {
  const bindings = readFileSync(join(import.meta.dir, "../../../🪝️host-ports/🕸️wasm-bindings/🟦️.ts"), "utf8");
  const plugin = omittedEnginesVitePluginV1(omittedEnginesV1(["surface", "graph"]));
  const define = (plugin as unknown as { config: () => { define: Record<string, string> } }).config().define;
  let code = new Bun.Transpiler({ loader: "ts" }).transformSync(bindings);
  for (const [name, value] of Object.entries(define)) code = code.replaceAll(name, value);
  const bundle = await rollup({
    input: "bindings",
    plugins: [plugin as never, { name: "fixture", resolveId: (id) => (id === "bindings" ? "\0bindings" : id.endsWith("/🧭️omission/🟦️.ts") ? "\0message" : id.startsWith("@semio-tech/") ? "\0package:" + id : undefined), load: (id) => (id === "\0bindings" ? code : id === "\0message" ? `export const omittedEngineMessageV1 = ${omittedEngineMessageV1.toString()};` : id.startsWith("\0package:") ? `export const loaded = ${JSON.stringify(id.slice(9))};` : undefined) }],
  });
  const { output } = await bundle.generate({ format: "es" });
  const chunks = output.flatMap((item) => (item.type === "chunk" ? [item] : []));
  const modules = chunks.flatMap((chunk) => chunk.moduleIds);
  for (const [engine, name] of Object.entries(OPTIONAL_ENGINES_V1)) assert.equal(modules.some((id) => id.includes(name) || id.endsWith(":" + engine)), engine === "surface" || engine === "graph", engine);
  const entry = chunks.find((chunk) => chunk.isEntry)!.code;
  const loaders = (await import("data:text/javascript;base64," + Buffer.from(entry.replace(/import\(['"]\.\/[^'"]+['"]\)/gu, "Promise.resolve({})")).toString("base64"))).WASM_BINDINGS_V1 as Record<string, () => Promise<unknown>>;
  for (const engine of ["flow", "editor"]) await assert.rejects(loaders[engine]!(), new RegExp(`${engine} engine[\\s\\S]*${engine}-Engine`, "u"));
  await assert.doesNotReject(loaders.surface!());
});

test("the build environment declares engines, and an unset one declares nothing", () => {
  for (const row of fixture.environments) assert.deepEqual(declaredEnginesV1(row.environment) ?? null, row.declared, row.id);
});

test("only selected Flow resolves its managed delivery", () => {
  for (const row of fixture.deliveryCases) {
    let calls = 0;
    const delivery = selectedEngineDeliveryV1(omittedEnginesV1(row.engines ?? undefined), "flow", () => { calls++; return "published"; });
    assert.equal(calls, Number(row.resolve), row.id);
    assert.equal(delivery, row.resolve ? "published" : undefined, row.id);
  }
  assert.throws(() => selectedEngineDeliveryV1([], "flow", () => { throw Error("missing Flow receipt"); }), /missing Flow receipt/u);
});

test("omitting Flow preserves the generic missing-Wasm stub", () => {
  const plugin = playgroundFlowWasmDevStubPlugin(process.cwd()) as unknown as { resolveId: (id: string, importer: string) => string | undefined; load: (id: string) => string | undefined };
  const id = plugin.resolveId("@semio-tech/__missing_engine__/pkg/entry.js", import.meta.path);
  assert.ok(id);
  assert.ok(plugin.load(id));
});

test("selected Flow remains a required distribution artifact", () => {
  const products = resolve(process.cwd(), ".cache/b/p/m"), request = flowBrowserPackageRequestV1(products, { version: 1, mode: "release" });
  for (const row of fixture.deliveryCases) {
    const environment = row.engines === null ? {} : { SEMIO_SITE_ENGINES: row.engines.join(",") };
    const inputs = distributionArtifactInputsV1(products, "release", environment);
    assert.equal(inputs.some(input => input.path === request.path && input.owner === request.owner), row.resolve, row.id);
  }
});

test("selected Flow resolves the declared publication", () => {
  const root = resolve(process.cwd(), ".cache/b/p/m/browser/release/flow");
  const plugin = playgroundFlowWasmDevStubPlugin(process.cwd(), { version: 1, kind: "publication", root }) as unknown as { resolveId: (id: string, importer: string) => string | undefined };
  assert.equal(plugin.resolveId("@semio-tech/flow-core", import.meta.path), join(root, "flow_core.js"));
});


test("editor-only builds omit Graph while selected and undeclared Graph remain available", () => {
  const graph = "@semio-tech/framework-os-node-graph-rs";
  const plugin = omittedEnginesVitePluginV1(omittedEnginesV1(["editor"], true)) as unknown as {resolveId: (id: string) => string | undefined; load: (id: string) => string | undefined};
  const host = plugin.resolveId(graph + "/index");
  assert.ok(host);
  assert.match(plugin.load(host)!, /NodeGraphHost/u);
  assert.ok(plugin.resolveId(graph + "/framework_os_node_graph.js"));
  for (const engines of [undefined, ["editor", "graph"]]) {
    const selected = omittedEnginesVitePluginV1(omittedEnginesV1(engines, true)) as unknown as {resolveId: (id: string) => string | undefined};
    assert.equal(selected.resolveId(graph + "/index"), undefined);
    assert.equal(selected.resolveId(graph + "/framework_os_node_graph.js"), undefined);
  }
});

test("editor preview bundles a localized Graph refusal without Graph Wasm", async () => {
  const bindings = readFileSync(join(import.meta.dir, "../../../🪝️host-ports/🕸️wasm-bindings/🟦️.ts"), "utf8");
  const plugin = omittedEnginesVitePluginV1(omittedEnginesV1(["editor"], true));
  const define = (plugin as unknown as { config: () => { define: Record<string, string> } }).config().define;
  let code = new Bun.Transpiler({ loader: "ts" }).transformSync(bindings);
  for (const [name, value] of Object.entries(define)) code = code.replaceAll(name, value);
  const bundle = await rollup({ input: "entry", plugins: [plugin as never, {
    name: "graph-preview-fixture",
    resolveId(id) {
      if (id === "entry") return "\0entry";
      if (id === "bindings") return "\0bindings";
      if (id.endsWith("/🕸️NodeGraph/📦️packages/🦀️rust/🟦️.tsx")) return "\0real-graph-barrel";
      if (id.endsWith("/🧭️omission/🟦️.ts")) return "\0message";
      if (id === "react" || id === "@semio-tech/ui-react") return "\0mock:" + id;
      if (id.startsWith("@semio-tech/")) return "\0package:" + id;
    },
    load(id) {
      if (id === "\0entry") return `import { NodeGraphHost, useClient } from "@semio-tech/framework-os-node-graph-rs/index"; export { NodeGraphHost, useClient }; export { WASM_BINDINGS_V1 } from "bindings";`;
      if (id === "\0real-graph-barrel") return `export const NodeGraphHost = () => "real"; export const useClient = () => "real shared helper";`;
      if (id === "\0bindings") return code;
      if (id === "\0message") return `export const omittedEngineMessageV1 = ${omittedEngineMessageV1.toString()};`;
      if (id === "\0mock:react") return `export const createElement = (type, props, text) => ({type, props, text});`;
      if (id === "\0mock:@semio-tech/ui-react") return `export const useUiTranslation = () => ({i18n: {language: globalThis.__graphPreviewLanguage}});`;
      if (id.startsWith("\0package:")) return `export const loaded = true;`;
      if (id.endsWith("/🕸️graph-unavailable/🟦️.tsx")) return new Bun.Transpiler({ loader: "tsx" }).transformSync(readFileSync(id, "utf8"));
    },
  }] });
  const { output } = await bundle.generate({ format: "es" });
  const chunks = output.filter(item => item.type === "chunk");
  assert.ok(!chunks.flatMap(chunk => chunk.moduleIds).some(id => id.includes("framework_os_node_graph.js")));
  const entry = chunks.find(chunk => chunk.isEntry)!.code;
  const result = await import("data:text/javascript;base64," + Buffer.from(entry.replace(/import\(['"]\.\/[^'"]+['"]\)/gu, "Promise.resolve({})")).toString("base64"));
  const global = globalThis as typeof globalThis & { __graphPreviewLanguage?: string };
  try {
    delete global.__graphPreviewLanguage;
    assert.equal(result.NodeGraphHost({}), null);
    assert.equal(result.useClient(), "real shared helper");
    global.__graphPreviewLanguage = "fr";
    assert.equal(result.NodeGraphHost({}), null);
    global.__graphPreviewLanguage = "en-US";
    assert.match(result.NodeGraphHost({}).text, /graph engine/u);
    assert.equal(result.NodeGraphHost({}).props.role, "status");
    global.__graphPreviewLanguage = "de-DE";
    assert.match(result.NodeGraphHost({}).text, /Graph-Engine/u);
    await assert.rejects(result.WASM_BINDINGS_V1.nodeGraph(), /graph engine/u);
  } finally { delete global.__graphPreviewLanguage; await bundle.close(); }
});

test("Vite links the real Graph source barrel with the preview host override", async () => {
  const graph = "@semio-tech/framework-os-node-graph-rs/index";
  const result = await build({
    configFile: false,
    logLevel: "silent",
    plugins: [omittedEnginesVitePluginV1(omittedEnginesV1(["editor"], true)) as never, {
      name: "graph-preview-entry",
      resolveId: id => id === "graph-preview-entry" ? "\0graph-preview-entry" : undefined,
      load: id => id === "\0graph-preview-entry" ? `export { NodeGraphHost, useClient } from ${JSON.stringify(graph)};` : undefined,
    }],
    build: { write: false, minify: false, rollupOptions: {
      input: "graph-preview-entry",
      preserveEntrySignatures: "strict",
      external: (id, importer) => id === "react" || id === "@semio-tech/ui-react" || Boolean(importer?.endsWith("/🕸️NodeGraph/🟦️.tsx")),
    } },
  });
  const outputs = Array.isArray(result) ? result : [result];
  const chunks = outputs.flatMap(row => row.output.filter(item => item.type === "chunk"));
  assert.ok(chunks.some(chunk => chunk.moduleIds.some(id => id.endsWith("/🕸️NodeGraph/🟦️.tsx"))));
  assert.ok(!chunks.flatMap(chunk => chunk.moduleIds).some(id => id.includes("framework_os_node_graph.js")));
  assert.ok(chunks.some(chunk => chunk.exports.includes("NodeGraphHost") && chunk.exports.includes("useClient")));
});
