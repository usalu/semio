import { afterAll, expect, test } from "bun:test";
import { build } from "esbuild";
import { build as buildVite } from "vite";
import Ajv2020 from "ajv/dist/2020";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative, resolve } from "node:path";
import { linkDistributionEntry } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };
import schema from "./🧫️fixtures/🔣️schema.json" with { type: "json" };

test("the neutral linkage fixture follows its schema", () => {
  const valid = new Ajv2020().compile(schema);
  expect(valid(fixture), JSON.stringify(valid.errors)).toBe(true);
});

const root = mkdtempSync(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "linkage-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));
for (const [path, content] of Object.entries(fixture.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
symlinkSync(join(import.meta.dir, ...Array(8).fill(".."), "node_modules"), join(root, "node_modules"), "junction");

/** 🔮️ esbuild stops linking while a file is missing, so the oracle finds the missing file first and the missing export with that file set aside. */
test("every missing export and file of the entry is listed at once, as an independent bundler finds them", async () => {
  const linked = await linkDistributionEntry({ workspace: relative(process.cwd(), root), entry: fixture.entry, rendererRoot: root, renderer: "react" });
  expect(linked.problems).toEqual(fixture.problems);
  expect(linked.modules).toBe(2);
  const errors = (external: string[]) => build({ absWorkingDir: root, entryPoints: [fixture.entry], bundle: true, write: false, format: "esm", logLevel: "silent", external: ["react", "*.svg", "./🤖️generated/*", "@semio-tech/*", ...external] }).then(() => [], error => (error.errors as { text: string }[]).map(row => row.text));
  const oracle = [...await errors([]), ...await errors(["./nowhere.ts"])];
  for (const name of fixture.missing) expect(oracle.join("\n"), name).toContain(name);
  expect(oracle).toHaveLength(fixture.missing.length);
});

test("the selected renderer is linked while other virtual modules and the unused renderer stay outside", async () => {
  const linked = await linkDistributionEntry({ workspace: root, entry: fixture.renderer.entry, rendererRoot: root, renderer: "react" });
  expect(linked.problems).toEqual(fixture.renderer.problems);
  expect(linked.modules).toBe(3);
  expect(linked.problems.join("\n")).not.toContain(fixture.renderer.unused);
  const errors = await build({ absWorkingDir: root, entryPoints: [fixture.renderer.entry], bundle: true, write: false, format: "esm", logLevel: "silent", external: ["virtual:generated-other"], treeShaking: false, alias: { "virtual:semio-active-renderer": join(root, "🖥️renderer/⚛️react.ts") } }).then(() => [], error => (error.errors as { text: string }[]).map(row => row.text));
  expect(errors.join("\n")).toContain("absentSelected");
  expect(errors.join("\n")).not.toContain(fixture.renderer.unused);
});

test("the selected adapter must exist and another selection follows its own adapter", async () => {
  const missing = await linkDistributionEntry({ workspace: root, entry: fixture.renderer.entry, rendererRoot: join(root, "missing"), renderer: "react" });
  expect(missing.problems).toEqual(["no file missing/🖥️renderer/⚛️react.ts for virtual:semio-active-renderer from src/renderer-entry.ts"]);
  const other = await linkDistributionEntry({ workspace: root, entry: fixture.renderer.entry, rendererRoot: root, renderer: "wgpu" });
  expect(other.problems).toEqual(["missing export absentUnused in src/unused.ts"]);
  expect(other.modules).toBe(3);
});

test("authored CommonJS exposes default and named exports as Vite and esbuild do", async () => {
  const { entry, message } = fixture.commonjs;
  const linked = await linkDistributionEntry({ workspace: root, entry, rendererRoot: root, renderer: "react" });
  expect(linked.problems).toEqual([]);
  expect(linked.modules).toBe(2);
  const compiled = await build({ absWorkingDir: root, entryPoints: [entry], platform: "node", bundle: true, write: false, format: "esm" });
  const result = await import(`data:text/javascript;base64,${Buffer.from(compiled.outputFiles[0]!.contents).toString("base64")}`);
  expect(result.result).toEqual([message, message]);
});

test("the browser linkage preflight reports a missing module inside its worker", async () => {
  const { entry, source, missing } = fixture.worker;
  const linked = await linkDistributionEntry({ workspace: root, entry, rendererRoot: root, renderer: "react" });
  expect(linked.problems).toEqual([missing]);
  expect(linked.modules).toBe(2);
  const errors = await build({ absWorkingDir: root, entryPoints: [source], bundle: true, write: false, logLevel: "silent" }).then(() => [], error => (error.errors as { text: string }[]).map(row => row.text));
  expect(errors).toHaveLength(1);
  expect(errors[0]).toContain("./worker-dependency.ts");
});

test("the production entry excludes test-only imports exactly as the release Vite plugin does", async () => {
  const entry = "src/production-entry.ts";
  const { semioProductionTestBoundaryVitePlugin } = await import("../../../🔌️vite-plugins/🚧️production-test-boundary/🟦️.ts");
  const oracle = await buildVite({ configFile: false, root, logLevel: "silent", plugins: [semioProductionTestBoundaryVitePlugin()], build: { write: false, lib: { entry: join(root, entry), formats: ["es"] } } });
  expect(oracle).toHaveLength(1);
  expect(await linkDistributionEntry({ workspace: root, entry, rendererRoot: root, renderer: "react" })).toEqual({ modules: 1, problems: [] });
});

test("the browser linkage preflight follows an imported Vite worker URL", async () => {
  const entry = "src/worker-query-entry.ts";
  const { missing } = fixture.worker;
  await expect(buildVite({ configFile: false, root, logLevel: "silent", build: { write: false, lib: { entry: join(root, entry), formats: ["es"] } } })).rejects.toThrow("./worker-dependency.ts");
  expect(await linkDistributionEntry({ workspace: root, entry, rendererRoot: root, renderer: "react" })).toEqual({ modules: 2, problems: [missing] });
});
