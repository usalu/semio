import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "bun:test";
import { rollup } from "rollup";
import { declaredEnginesV1, omittedEngineMessageV1, omittedEnginesV1, omittedEnginesVitePluginV1, OPTIONAL_ENGINES_V1 } from "../🟦️.ts";
import fixture from "./🔣️.json" with { type: "json" };

test("a declaration leaves out every optional engine it does not name", () => {
  for (const row of fixture.declarations) {
    if (row.omitted === null) assert.throws(() => omittedEnginesV1(row.engines!), row.id);
    else assert.deepEqual(omittedEnginesV1(row.engines ?? undefined), row.omitted, row.id);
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
  for (const [engine, name] of Object.entries(OPTIONAL_ENGINES_V1)) assert.equal(modules.some((id) => id.includes(name) || id.endsWith(":" + engine)), engine === "surface", engine);
  const entry = chunks.find((chunk) => chunk.isEntry)!.code;
  const loaders = (await import("data:text/javascript;base64," + Buffer.from(entry.replace(/import\(['"]\.\/[^'"]+['"]\)/gu, "Promise.resolve({})")).toString("base64"))).WASM_BINDINGS_V1 as Record<string, () => Promise<unknown>>;
  for (const engine of ["flow", "editor"]) await assert.rejects(loaders[engine]!(), new RegExp(`${engine} engine[\\s\\S]*${engine}-Engine`, "u"));
  await assert.doesNotReject(loaders.surface!());
});

test("the build environment declares engines, and an unset one declares nothing", () => {
  for (const row of fixture.environments) assert.deepEqual(declaredEnginesV1(row.environment) ?? null, row.declared, row.id);
});
