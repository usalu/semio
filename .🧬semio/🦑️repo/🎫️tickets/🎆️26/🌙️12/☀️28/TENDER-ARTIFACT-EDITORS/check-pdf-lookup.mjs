import { readFile } from "node:fs/promises";
import { DatabaseSync } from "node:sqlite";
const root = new URL("../../../../../../../", import.meta.url);
const fixture = await readFile(new URL("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🧬️schema/🪪️stream-roles/🔣️lookup-vectors.txt", root), "utf8");
const db = new DatabaseSync(":memory:");
db.exec("CREATE TABLE objects (pos INTEGER, num INTEGER, gen INTEGER); CREATE TABLE keys (pos INTEGER, name TEXT);");
let count = 0;
try {
  for (const line of fixture.trim().split("\n")) {
    const [kind, items, target, expected] = line.split("|");
    db.exec("DELETE FROM objects; DELETE FROM keys;");
    for (const [pos, item] of items.split(",").filter(Boolean).entries()) {
      if (kind === "object") { const [num, gen] = item.split(":").map(Number); db.prepare("INSERT INTO objects VALUES (?, ?, ?)").run(pos, num, gen); }
      else db.prepare("INSERT INTO keys VALUES (?, ?)").run(pos, item);
    }
    const rows = kind === "object" ? db.prepare("SELECT pos FROM objects WHERE num = ? AND gen = ? ORDER BY pos").all(...target.split(":").map(Number)) : db.prepare("SELECT pos FROM keys WHERE name = ? COLLATE BINARY ORDER BY pos").all(target);
    const actual = kind === "unique" ? (db.prepare("SELECT name FROM keys GROUP BY name COLLATE BINARY HAVING COUNT(*) > 1").all().length ? "duplicate" : "unique") : rows.length === 0 ? "missing" : rows.length === 1 ? String(rows[0].pos) : "duplicate";
    if (actual !== expected) throw Error(`${line}: ${actual}`);
    count++;
  }
} finally { db.close(); }
console.log(`SQLite independently validated ${count} lookup vectors`);
