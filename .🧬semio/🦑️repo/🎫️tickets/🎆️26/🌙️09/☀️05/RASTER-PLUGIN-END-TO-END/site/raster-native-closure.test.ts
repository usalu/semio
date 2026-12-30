import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import fixture from "./raster-native-closure.json";

const workspace = process.cwd();
const os = join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules");

const cases = fixture.targets.flatMap(({ target, cfg }) => fixture.units.map(unit => ({ target, cfg, ...unit })));

test.each(cases)("Rust source boundary for $target $path", async ({ cfg, path, ownedSources }) => {
  const { readRustSourceClosureV1, rustSourceCountsV1 } = await import(join(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
  const packagedEntry = path.endsWith("📦️packages/🦀️rust/🦀️.rs");
  const entry = join(path.startsWith("🧰️framework/") ? workspace : os, path);
  const manifestDirectory = packagedEntry ? dirname(entry) : join(dirname(entry), "📦️packages/🦀️rust");
  type Boundary = { maxSourceBytes: number; maxSourceFiles: number; maxActiveLines: number };
  const manifest = Bun.TOML.parse(await readFile(join(manifestDirectory, "Cargo.toml"), "utf8")) as { package: { metadata: { semio: { "rust-source-boundary": Boundary } } } };
  const boundary = manifest.package.metadata.semio["rust-source-boundary"];
  const closure = await readRustSourceClosureV1([entry], workspace, cfg, async (input: string) => {
    try {
      return await readFile(input);
    } catch (error) {
      if ((error as NodeJS.ErrnoException).code === "ENOENT") return null;
      throw error;
    }
  }, { manifestDirectory, generated() {} });
  using independent = new Database(":memory:");
  independent.run("CREATE TABLE sources(path TEXT PRIMARY KEY, bytes INTEGER, active_lines INTEGER)");
  const insert = independent.query("INSERT INTO sources VALUES (?,?,?)");
  for (const row of closure) {
    if (row.kind === "source") insert.run(row.path, (await readFile(join(workspace, row.path))).byteLength, row.activeLines);
  }
  const exact = independent.query("SELECT COUNT(*) AS files, SUM(bytes) AS bytes, SUM(active_lines) AS lines FROM sources").get() as { files: number; bytes: number; lines: number };
  const accounted = rustSourceCountsV1(closure);
  expect([accounted.files, accounted.bytes, accounted.lines]).toEqual([exact.files, exact.bytes, exact.lines]);
  expect(exact.bytes).toBeLessThanOrEqual(boundary.maxSourceBytes);
  expect(exact.files).toBeLessThanOrEqual(boundary.maxSourceFiles);
  expect(exact.lines).toBeLessThanOrEqual(boundary.maxActiveLines);
  const scopedPaths = fixture.units.flatMap(unit => unit.ownedSources);
  const replaySources = closure.flatMap(row => scopedPaths.filter(suffix => row.path.endsWith(suffix)));
  expect(replaySources.sort()).toEqual([...ownedSources].sort());
});
