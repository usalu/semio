import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import cases from "./cargo-collector-diagnostic-cases-dec13.json" with { type: "json" };

const { collectNativeCargoOrZeroV1 } = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🦀️native/🟦️.ts"));

for (const row of cases) {
  test(row.name, async () => {
    const reports: string[] = [];
    const result = await collectNativeCargoOrZeroV1("store", {
      dryRun: true, needBytes: 1, write: (line: string) => reports.push(line),
      run: async () => ({ code: row.code, stdout: row.stdout, stderr: row.stderr }),
    });
    const details = row.detail ? `: ${row.detail}` : "";
    expect(result).toBe(0);
    expect(reports.at(-1)).toBe(`[repo cache] cargo-unit-hashes: Native Cargo collection failed with exit code ${row.code}${details}; the idle lanes are collected without it`);
  });
}

test("SQLite independently selects and bounds the decisive diagnostic", () => {
  using db = new Database(":memory:");
  const first = db.query<{ line: string }, [string]>(`
    WITH lines AS (
      SELECT key, trim(value, char(13, 9, 32)) AS line FROM json_each(?1)
      WHERE trim(value, char(13, 9, 32)) <> ''
    ), fatal AS (
      SELECT line FROM lines WHERE lower(line) LIKE 'error:%' OR lower(line) LIKE 'error[%'
        OR lower(line) LIKE 'fehler:%' OR lower(line) LIKE 'fatal:%' OR lower(line) LIKE 'panic:%'
      ORDER BY key DESC LIMIT 1
    )
    SELECT substr(coalesce((SELECT line FROM fatal),
      (SELECT group_concat(line, ' | ' ORDER BY key) FROM (SELECT * FROM lines ORDER BY key DESC LIMIT 3))), 1, 512) AS line
  `);
  for (const row of cases) expect(first.get(JSON.stringify(row.stderr.split("\n")))?.line ?? "").toBe(row.detail);
});
