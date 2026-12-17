import { test, expect } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Database } from "bun:sqlite";
import fixture from "./xlsx-anchor-owner.json";
const root = resolve(import.meta.dir, "../../../../../../..");
const base = resolve(root, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor");
test("anchor revision has one distinct commands-dependent owner", () => {
 const commands = readFileSync(resolve(base, "🎮️commands/🦀️.rs"), "utf8");
 const manifest = readFileSync(resolve(base, "🎮️commands/🔖️revision/📦️packages/🦀️rust/Cargo.toml"), "utf8");
 const consumer = readFileSync(resolve(base, "array-creation-work.rs"), "utf8");
 const duplicate = new RegExp(`\\bmod\\s+${fixture.duplicateModule}\\s*;`).test(commands);
 const dependency = manifest.includes("semio-s-artifact-stdio-xlsx-base-commands");
 const uses = consumer.includes(fixture.standaloneCrate.replaceAll("-", "_"));
 const db = new Database(":memory:");
 try { const oracle = db.query("select ?1 and ?2 and not ?3").values(dependency, uses, duplicate)[0]![0]; expect(Boolean(oracle)).toBe(true); expect({dependency,uses,duplicate}).toEqual({dependency:fixture.standaloneUsesCommands,uses:fixture.editorUsesStandalone,duplicate:fixture.commandsContainsDuplicate}); } finally { db.close(); }
});
