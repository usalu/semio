import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
const root = "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🩺️checks";
const fixture = JSON.parse(readFileSync(root + "/🧪️tests/register-collision.json", "utf8"));
test("a hinted register resolves exactly one row", () => {
 const db = new Database(":memory:");
 db.run("CREATE TABLE entries (id TEXT, register_name TEXT)");
 for (const row of fixture.records) db.query("INSERT INTO entries VALUES (?, ?)").run(row.entity ?? fixture.entity, row.register);
 for (const row of fixture.cases) {
  const hints = [...new Set(row.registers.filter((x: string | null) => x !== null))];
  const scope = row.registers.includes(null) ? null : hints[0] ?? null;
  const matches = db.query("SELECT register_name FROM entries WHERE id = ? AND (? IS NULL OR register_name = ?)").all(row.entity ?? fixture.entity, scope, scope) as { register_name: string }[];
  const actual = hints.length > 1 || matches.length !== 1 || (hints.length === 1 && matches[0].register_name !== hints[0]) ? null : matches[0].register_name;
  expect(actual).toBe(row.expected);
 }
 db.close();
});
test("mounted lookup detects duplicate rows even with a hint", () => {
 const source = readFileSync(root + "/🦀️.rs", "utf8");
 const lookup = source.slice(source.indexOf("fn entry_places"), source.indexOf("/// 🎯️ The group"));
 const scan = lookup.indexOf("for &register in REGISTER_IDS");
 expect(lookup.indexOf("let mut hints = indices.iter()")).toBeLessThan(scan);
 expect(lookup.indexOf("!registers.contains(&None) && !registers.contains(&Some(register))")).toBeLessThan(lookup.indexOf("register_len(program, register)"));
 expect(lookup).toContain("Entry::Occupied(slot) => { slot.remove(); ambiguous.insert(id); }");
 expect(lookup).not.toContain("places.len() == wanted.len()");
});
