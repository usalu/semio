import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🗃️geometry-cache/🧪️tests/🔬️unit/🔑️values.json" with { type: "json" };

test("fingerprint feed is funded and matches the neutral byte sequence", () => {
  const source = readFileSync(new URL("../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧾️domain/🗃️geometry-cache/🔑️value-key/🦀️.rs", import.meta.url), "utf8");
  expect(source).toContain("retained_clone_grant_admits");
  expect(source).toContain("source.reference_identity()");
  const out: Buffer[] = [];
  const len = (n: number) => { const b = Buffer.alloc(8); b.writeBigUInt64LE(BigInt(n)); return b; };
  for (const row of fixture.values) {
    const name = Buffer.from(row.name); out.push(len(name.length), name);
    if (row.value.kind === "number") { const b = Buffer.alloc(8); b.writeDoubleLE(row.value.value as number); out.push(Buffer.from([0]), b); }
    else if (row.value.kind === "flag") out.push(Buffer.from([1, row.value.value ? 1 : 0]));
    else { const text = Buffer.from(row.value.value as string); out.push(Buffer.from([2]), len(text.length), text); }
  }
  const db = new Database(":memory:");
  try { expect((db.query("SELECT lower(hex(?)) AS bytes").get(Buffer.concat(out)) as {bytes:string}).bytes).toBe(fixture.bytesHex); }
  finally { db.close(); }
});
