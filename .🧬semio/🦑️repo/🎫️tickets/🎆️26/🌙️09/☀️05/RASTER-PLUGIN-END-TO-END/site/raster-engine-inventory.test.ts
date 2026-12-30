import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { requirePinnedTestToolV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import { matchRasterEngineAssetsV1 } from "./release/engine-assets.ts";
import fixture from "./raster-engine-inventory.json";

test("the dependency inventory follows exactly the Wasm assets Vite emitted", () => {
  const oracle = spawnSync(requirePinnedTestToolV1("python"), ["-c", "import json,sqlite3,sys\nc=sqlite3.connect(':memory:')\nc.executescript('CREATE TABLE assets(path,digest); CREATE TABLE programs(label,digest);')\nfor row in json.load(open(sys.argv[1])):\n c.executescript('DELETE FROM assets; DELETE FROM programs;')\n c.executemany('INSERT INTO assets VALUES(?,?)',row['assets'].items()); c.executemany('INSERT INTO programs VALUES(?,?)',row['programs'].items())\n counts=[x[0] for x in c.execute('SELECT count(p.label) FROM assets a LEFT JOIN programs p USING(digest) GROUP BY a.path')]\n print(json.dumps('unknown' if 0 in counts else 'ambiguous' if any(n>1 for n in counts) else [x[0] for x in c.execute('SELECT DISTINCT p.label FROM assets a JOIN programs p USING(digest) ORDER BY p.label')]))", fileURLToPath(new URL("./raster-engine-inventory.json", import.meta.url))], { encoding: "utf8" });
  expect(oracle.status, oracle.stderr).toBe(0);
  expect(oracle.stdout.trim().split("\n").map(row => JSON.parse(row))).toEqual(fixture.map(row => row.selected ?? row.error));
  for (const row of fixture) {
    if (row.error) expect(() => matchRasterEngineAssetsV1(row.assets, row.programs)).toThrow(row.error);
    else expect(matchRasterEngineAssetsV1(row.assets, row.programs)).toEqual(row.selected);
  }
});
