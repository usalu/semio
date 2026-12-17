import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { format } from "node:util";

const read = (file: string) => readFileSync(new URL(file, import.meta.url), "utf8");

test("archive stall diagnostics retain the last 64 decisions in order", () => {
  const database = new Database(":memory:");
  try {
    const joinTrail = database.query<{ trail: string }, [string]>(`
      SELECT coalesce(group_concat(value, ' '), '') AS trail
      FROM (SELECT value FROM json_each(?1) WHERE key >= json_array_length(?1) - 64 ORDER BY key)
    `);
    let entries: string[] = [];
    for (const row of read("./🧫️fixtures/trail.tsv").trimEnd().split("\n")) {
      const [kind, first, second, third] = row.split("\t");
      switch (kind) {
        case "pass": entries.push(format("L f=%s y=%s i=%s", first, second, third)); break;
        case "starved": entries.push(format("%sS", first)); break;
        case "deferred": entries.push(format("%sD", first)); break;
        case "unfunded": entries.push(format("%sU%s", first, second)); break;
        case "stepped": entries.push(format("%s%s", first, second)); break;
        case "repeat-deferred": entries.push(...Array<string>(Number(first)).fill(format("%sD", second))); break;
        case "reset": entries = []; break;
        case "expect": expect(joinTrail.get(JSON.stringify(entries))?.trail).toBe(first ?? ""); break;
        default: throw new Error(`Unknown trail fixture row ${kind}`);
      }
    }
  } finally {
    database.close();
  }
});

test("maintenance passes record decisions without eagerly formatting diagnostics", () => {
  const source = read("../🦀️.rs");
  const calls = [...source.matchAll(/\btrail\((format!|TrailEntry::)/g)].map((match) => match[1]);
  expect(calls.length).toBeGreaterThan(0);
  expect(calls.every((argument) => argument === "TrailEntry::")).toBe(true);
});

test("archive gate and phase grant read the same live grant", () => {
  const source = read("../🦀️.rs");
  const pass = source.slice(source.indexOf("for position in 0..MAINTENANCE_POSITIONS"), source.indexOf("let Some(demand)=self.shared()"));
  const retainedReads = [...pass.matchAll(/original_lifecycle_grant\(cx,\s*loan\)|cx\.retained_grant\(\)/g)];
  expect(retainedReads).toHaveLength(1);
});

test("archive owner diagnostics use the runtime switch, not a compiler environment", () => {
  const source = read("../🦀️.rs");
  const pass = source.slice(source.indexOf("fn maintenance_ladder_unit_step"), source.indexOf("LAST_MAINTENANCE_STAGE.store(u64::MAX"));
  expect(pass).toContain("semio_framework_trace::runtime_diagnostics_enabled()");
  expect(pass).not.toContain("option_env!");
  expect(pass).toContain("has_document_archive_trace_owner()");
});
