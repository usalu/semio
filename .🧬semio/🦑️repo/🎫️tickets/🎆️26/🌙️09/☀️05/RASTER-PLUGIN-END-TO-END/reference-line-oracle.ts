/** 🧾️ Independent ordering and deduplication for the canonical reference-line fixture. */
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { resolve } from "node:path";
const requireDependency = createRequire(import.meta.url);
const { isEqual, orderBy, uniqWith } = requireDependency(resolve(process.argv[2]!));
const rows: Array<{ line: string; canonical: boolean }> = await Bun.file("🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧱️byte-reference/🧪️tests/🧫️fixtures/canonical-lines.json").json();
function canonical(line: string): boolean {
  if (!line || Buffer.byteLength(line, "utf8") > 8192) return false;
  const fields: Array<readonly [string, number, bigint, bigint]> = [];
  for (const token of line.split(",")) {
    const match = /^([0-9a-f]{64}):(?:(\d+)x(\d+)|(\d+)b)$/.exec(token);
    if (!match) return false;
    const [, root, width, height, size] = match;
    if (size !== undefined) {
      const first = BigInt(size);
      if (first < 1n || first > 1073741824n) return false;
      fields.push([root!, 1, first, 0n]);
    } else {
      const first = BigInt(width!);
      const second = BigInt(height!);
      if (first < 1n || first > 4294967295n || second < 1n || second > 4294967295n) return false;
      fields.push([root!, 0, first, second]);
    }
  }
  const normalized = uniqWith(orderBy(fields, [0, 1, 2, 3]), isEqual);
  return normalized.map(([root, kind, first, second]) => kind === 0 ? `${root}:${first}x${second}` : `${root}:${first}b`).join(",") === line;
}
for (const row of rows) assert.equal(canonical(row.line), row.canonical, row.line);
process.stdout.write(`${rows.length} shared reference syntax and ordering cases passed with lodash\n`);
