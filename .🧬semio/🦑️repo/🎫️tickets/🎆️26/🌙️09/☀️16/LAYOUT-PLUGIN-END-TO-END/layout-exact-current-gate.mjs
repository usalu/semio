/** 🔒️ Refuses a compiled Layout publication if any recorded source differs from the current checkout. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { isAbsolute, resolve, sep } from "node:path";

export function verifyExactCurrentSources(rows, root) {
  assert.ok(Array.isArray(rows) && rows.length > 0, "recorded source roster");
  const base = resolve(root), seen = new Set(); let checked = 0;
  for (const row of rows) {
    assert.ok(Array.isArray(row) && row.length === 2 && typeof row[0] === "string" && (row[1] === null || /^[0-9a-f]{64}$/.test(row[1])), "source row shape");
    const [name, expected] = row; const full = resolve(base, name);
    assert.ok(!isAbsolute(name) && full.startsWith(base + sep) && !seen.has(name), "source row remains unique within checkout"); seen.add(name);
    let actual = null;
    try { actual = createHash("sha256").update(readFileSync(full)).digest("hex"); }
    catch (error) { if (error?.code !== "ENOENT" && error?.code !== "ENOTDIR") throw error; }
    assert.equal(actual, expected, "published source differs from current checkout: " + name); checked++;
  }
  return checked;
}
