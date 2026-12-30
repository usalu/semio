import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
test("intrinsic media funds the same source it advances", () => {
  const media = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/🛫️intrinsic/🦀️.rs", "utf8");
  const body = media.split("fn advance_media_cursor(")[1].split("fn close_media_cursor(")[0];
  expect(body).toMatch(/cursor\.next_advance_work_demand_with_source\(source\)/);
  expect(body).toMatch(/cursor\.advance_intrinsic\(source, 1, scratch, effect\)/);
  const fixture = JSON.parse(readFileSync("🧰️framework/🔨️modules/🎒️pack/🌱️value/🛫️encode/🫳️borrowed/⏳️cursor/🧪️tests/🧫️fixtures/💸️work/🔣️.json", "utf8"));
  const db = new Database();
  try {
    const row = db.query("select ?1 + ?2 as quote, ?1 + ?3 as settled, ?1 < ?1 + ?2 as short").get(fixture.intrinsic, fixture.projectionQuote, fixture.projectionSettled) as { quote: number; settled: number; short: number };
    expect(row).toEqual({ quote: fixture.singleQuote, settled: fixture.singleSettled, short: 1 });
  } finally { db.close(); }
});
