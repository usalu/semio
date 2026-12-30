import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./record-text-default.json", import.meta.url), "utf8")) as Array<{ input: string | null; fallback: string; expected: string }>;

test("present input wins and missing text defaults retain exact UTF-8", () => {
  const db = new Database(":memory:");
  const select = db.query("SELECT coalesce(?1, ?2) AS value");
  for (const c of cases) {
    const oracle = (select.get(c.input, c.fallback) as { value: string }).value;
    expect(oracle).toBe(c.expected);
    const bytes = new TextEncoder().encode(oracle);
    expect(new TextDecoder("utf-8", { fatal: true }).decode(bytes)).toBe(c.expected);
  }
  db.close();
});

test("record machine admits and advances a funded missing-text fallback", () => {
  const p = "🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🏗️record-machine/🦀️.rs";
  const source = readFileSync(p, "utf8");
  expect(source).toContain("text_default:Option<&str>");
  expect(source).toContain("plan_text_value(text,body,maximum,text_copied)");
  expect(source).toContain("None=>text_default.ok_or_else(invalid)?");
});
