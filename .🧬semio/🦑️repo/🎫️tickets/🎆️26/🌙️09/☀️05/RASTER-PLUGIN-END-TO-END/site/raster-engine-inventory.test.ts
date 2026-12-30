import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import { matchRasterEngineAssetsV1 } from "./release/engine-assets.ts";
import fixture from "./raster-engine-inventory.json";

test("the dependency inventory follows exactly the Wasm assets Vite emitted", () => {
  const oracle = new Database(":memory:", { strict: true });
  try {
    const matches = oracle.query<{ label: string | null; matches: number }, [string, string]>(`
      SELECT MIN(programs.key) AS label, COUNT(programs.key) AS matches
      FROM json_each(?) AS assets
      LEFT JOIN json_each(?) AS programs ON assets.value = programs.value
      GROUP BY assets.key
    `);
    for (const row of fixture) {
      const results = matches.all(JSON.stringify(row.assets), JSON.stringify(row.programs));
      const expected = row.selected ?? row.error;
      if (results.some(result => result.matches === 0)) expect(expected).toBe("unknown");
      else if (results.some(result => result.matches > 1)) expect(expected).toBe("ambiguous");
      else expect([...new Set(results.flatMap(result => result.label === null ? [] : [result.label]))].sort()).toEqual(expected);

      if (row.error) expect(() => matchRasterEngineAssetsV1(row.assets, row.programs)).toThrow(row.error);
      else expect(matchRasterEngineAssetsV1(row.assets, row.programs)).toEqual(row.selected);
    }
  } finally {
    oracle.close();
  }
});
