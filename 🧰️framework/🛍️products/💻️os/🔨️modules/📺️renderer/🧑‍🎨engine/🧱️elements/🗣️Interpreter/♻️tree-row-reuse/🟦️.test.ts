import { describe, expect, it } from "bun:test";
import { Database } from "bun:sqlite";
import vectors from "./📋️vectors.json";
import { beginTreeWalkV1, createTreeRowReuseV1, endTreeWalkV1, reuseTreeRowV1 } from "./🟦️.ts";

describe("tree row reuse", () => {
  it("follows the language-neutral walk vectors", () => {
    const reuse = createTreeRowReuseV1();
    const rows = new Map<string, object>();
    const oracle = new Database(":memory:");
    oracle.run("CREATE TABLE previous (id TEXT PRIMARY KEY, inputs TEXT, row TEXT)");
    oracle.run("CREATE TABLE current (id TEXT PRIMARY KEY, inputs TEXT, row TEXT)");
    for (const walk of vectors.walks) {
      beginTreeWalkV1(reuse, ["scope"]);
      oracle.run("DELETE FROM current");
      for (const { id, inputs, row } of walk) {
        const prior = oracle.query("SELECT row FROM previous WHERE id = ? AND inputs = ?").get(id, JSON.stringify(inputs)) as { row: string } | null;
        expect(prior?.row ?? row).toBe(row);
        oracle.run("INSERT OR REPLACE INTO current VALUES (?, ?, ?)", [id, JSON.stringify(inputs), prior?.row ?? row]);
        const actual = reuseTreeRowV1(reuse, id, inputs, () => ({}));
        if (rows.has(row)) expect(actual).toBe(rows.get(row));
        else { expect([...rows.values()]).not.toContain(actual); rows.set(row, actual); }
      }
      endTreeWalkV1(reuse);
      oracle.run("DELETE FROM previous");
      oracle.run("INSERT INTO previous SELECT * FROM current");
    }
    oracle.close();
  });

  it("uses ordered Object.is and snapshots input arrays", () => {
    const reuse = createTreeRowReuseV1();
    const object = {};
    const inputs: unknown[] = [object, NaN, 0];
    beginTreeWalkV1(reuse, [object]);
    const first = reuseTreeRowV1(reuse, "a", inputs, () => ({}));
    inputs[2] = -0;
    endTreeWalkV1(reuse);
    beginTreeWalkV1(reuse, [object]);
    expect(reuseTreeRowV1(reuse, "a", [object, NaN, 0], () => ({}))).toBe(first);
    expect(reuseTreeRowV1(reuse, "a", [object, NaN, -0], () => ({}))).not.toBe(first);
    expect(reuseTreeRowV1(reuse, "a", [NaN, object, -0], () => ({}))).not.toBe(first);
    endTreeWalkV1(reuse);
    beginTreeWalkV1(reuse, [{}]);
    expect(reuseTreeRowV1(reuse, "a", [object, NaN, 0], () => ({}))).not.toBe(first);
    endTreeWalkV1(reuse);
  });

  it("clears per-walk lookup maps", () => {
    const reuse = createTreeRowReuseV1();
    beginTreeWalkV1(reuse, []);
    reuse.keysByDomId.set("a", "key");
    reuse.pickTargets.set("a", { key: "key", granularity: "piece" });
    endTreeWalkV1(reuse);
    beginTreeWalkV1(reuse, []);
    expect(reuse.keysByDomId.size).toBe(0);
    expect(reuse.pickTargets.size).toBe(0);
  });
});
