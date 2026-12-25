import { afterAll, expect, test } from "bun:test";
import { build } from "esbuild";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { linkDistributionEntry } from "../🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json" with { type: "json" };

const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "linkage-"));
afterAll(() => rmSync(root, { recursive: true, force: true }));
for (const [path, content] of Object.entries(fixture.files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), content); }
symlinkSync(join(import.meta.dir, ...Array(8).fill(".."), "node_modules"), join(root, "node_modules"), "junction");

/** 🔮️ esbuild stops linking while a file is missing, so the oracle finds the missing file first and the missing export with that file set aside. */
test("every missing export and file of the entry is listed at once, as an independent bundler finds them", async () => {
  const linked = await linkDistributionEntry({ workspace: root, entry: fixture.entry });
  expect(linked.problems).toEqual(fixture.problems);
  expect(linked.modules).toBe(2);
  const errors = (external: string[]) => build({ absWorkingDir: root, entryPoints: [fixture.entry], bundle: true, write: false, format: "esm", logLevel: "silent", external: ["react", "*.svg", "./🤖️generated/*", "@semio-tech/*", ...external] }).then(() => [], error => (error.errors as { text: string }[]).map(row => row.text));
  const oracle = [...await errors([]), ...await errors(["./nowhere.ts"])];
  for (const name of fixture.missing) expect(oracle.join("\n"), name).toContain(name);
  expect(oracle).toHaveLength(fixture.missing.length);
});
