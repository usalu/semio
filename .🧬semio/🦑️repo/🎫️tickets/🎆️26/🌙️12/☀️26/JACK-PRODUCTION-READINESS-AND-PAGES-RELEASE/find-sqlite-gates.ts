import { readFile } from "node:fs/promises";
import { join } from "node:path";
const seal = await Bun.file(join(import.meta.dirname, "🗑️generated/jack-golden-overlay-seal.json")).json();
for (const row of seal.rows) {
  if (!row.path.endsWith(".rs")) continue;
  const text = await readFile(join(seal.overlay, row.path), "utf8");
  const lines = text.split("\n");
  for (let i = 0; i < lines.length; i++) if (/populated_public_owner|hoisted_snapshot_10|sqlite_snapshot_jack|retirement.*edit|edit.*retirement/i.test(lines[i])) console.log(`${row.path}:${i + 1}:${lines[i].trim()}`);
}
