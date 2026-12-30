import { expect, test } from "bun:test";
import { resolve } from "node:path";
import { readFileSync } from "node:fs";
import { build } from "esbuild";
import { build as buildVite } from "vite";
import { remodelBrowserStoreDefinesV1 } from '../../../../../../../✏️s/🧑\u200d💻dev/🎭️variants/📸️remodel/🏗️builder/🌐️vite/🏪️browser-store.ts';
import fixture from "./🧫️remodel-vite-release-scope.json" with { type: "json" };

const contribution = JSON.parse(readFileSync("✏️s/🧑‍💻dev/🎭️variants/📸️remodel/🧬️schema/🔣️.json", "utf8"));

test("Remodel declares a Vite release entry distinct from the dev server", () => {
  expect(contribution.viteConfig).toBe(fixture.serve);
  expect(contribution.releaseViteConfig).toBe(fixture.release);
});

for (const [mode, expected] of [["serve", true], ["release", false]] as const) test(`Remodel ${mode} uses the activation owner only for serve`, async () => {
  const result = await build({ absWorkingDir: process.cwd(), entryPoints: [resolve(fixture[mode])], bundle: true, write: false, metafile: true, logLevel: "silent", platform: "node", format: "esm", packages: "external" });
  const closure = Object.keys(result.metafile!.inputs);
  expect(closure.includes(fixture.serveOwner)).toBe(expected);
  expect(closure.includes(fixture.releaseOwner)).toBe(mode === "release");
});

for (const row of fixture.browserStore) test(`Vite exposes the browser store to dynamic lookup in ${row.name}`, async () => {
  const result = await buildVite({
    configFile: false, logLevel: "silent",
    define: remodelBrowserStoreDefinesV1(row.environment),
    build: { write: false, minify: false, lib: { entry: resolve(import.meta.dir, "🧪️vite-meta-fixture.mjs"), formats: ["es"] } },
  });
  const emitted = Array.isArray(result) ? result[0] : result;
  if (!("output" in emitted)) throw Error("Vite fixture produced no output");
  const code = emitted.output.find(chunk => chunk.type === "chunk")?.code;
  if (!code) throw Error("Vite fixture produced no entry");
  const module = await import("data:text/javascript;base64," + Buffer.from(code).toString("base64"));
  expect(module.pick("VITE_S_BROWSER_STORE")).toBe(row.visible ? "1" : undefined);
});
