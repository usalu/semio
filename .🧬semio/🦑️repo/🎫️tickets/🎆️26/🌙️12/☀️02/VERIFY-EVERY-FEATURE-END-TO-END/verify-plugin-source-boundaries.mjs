import assert from "node:assert/strict";
import { readFile, stat } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import fixture from "./plugin-source-boundary-fixture.json";
import { createRustSourceAnalysisV1, readRustSourceClosureV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url));
const policy = await Bun.file(join(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json")).json();
const sql = new Database(":memory:");
const observed = [];
try {
  const sum = sql.query(`
    SELECT count(*) AS files, sum(value ->> 'bytes') AS bytes, sum(value ->> 'lines') AS lines
    FROM json_each(?)
  `);
  for (const { directory, features, tests = [] } of fixture.packages) {
    const manifest = join(workspace, directory, "📦️packages", "🦀️rust", "Cargo.toml");
    const data = Bun.TOML.parse(await Bun.file(manifest).text());
    const scoped = data.package.metadata.semio["rust-source-boundary"];
    const total = [...Object.values(policy)].find(section => section?.sourceBoundary)?.sourceBoundary;
    assert.ok(total, "the native source boundary policy exists");
    const limits = Object.fromEntries(["maxSourceFiles", "maxSourceBytes", "maxActiveLines"].map(key => [key, Math.min(scoped[key], total[key])]));
    const targets = [
      { name: "library", path: data.lib.path, cfg: [] },
      ...features.map(feature => ({ name: "library " + feature, path: data.lib.path, cfg: ["feature=" + feature] })),
      ...tests.map(name => {
        const test = data.test?.find(entry => entry.name === name);
        assert.ok(test?.path, "missing Cargo test target " + name);
        return { name, path: test.path, cfg: ["test"] };
      }),
    ];
    for (const target of targets) {
      const inputs = await readRustSourceClosureV1(
        [resolve(dirname(manifest), target.path)], workspace, [...fixture.platform, ...target.cfg],
        path => readFile(path).catch(error => { if (error.code === "ENOENT") return null; throw error; }),
        { manifestDirectory: dirname(manifest), generated: () => undefined }, createRustSourceAnalysisV1(),
      );
      const physical = await Promise.all(inputs.map(async input => ({
        bytes: (await stat(resolve(workspace, input.path))).size,
        lines: input.activeLines,
      })));
      const measured = sum.get(JSON.stringify(physical));
      assert.equal(measured.bytes, inputs.reduce((bytes, input) => bytes + input.bytes, 0), "physical source bytes match the admission reader");
      if (target.cfg.includes("test")) assert.ok(inputs.some(input => input.path.endsWith("📋️child-row.rs")), "the test target admits the production child-row source");
      observed.push({ packageName: data.package.name, target: target.name, measured, limits });
    }
  }
} finally {
  sql.close();
}
console.log(JSON.stringify(observed));
for (const { packageName, measured, limits } of observed) {
  assert.ok(measured.files <= limits.maxSourceFiles, packageName + " file boundary");
  assert.ok(measured.bytes <= limits.maxSourceBytes, packageName + " byte boundary");
  assert.ok(measured.lines <= limits.maxActiveLines, packageName + " active line boundary");
}
