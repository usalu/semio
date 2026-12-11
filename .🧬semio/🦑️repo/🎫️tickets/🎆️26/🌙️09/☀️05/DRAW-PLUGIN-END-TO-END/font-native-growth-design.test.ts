/** 🧪️ Models the proposed paged native gap transition against the shared neutral case. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../../../../../../../🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🧩️context/🪄️apply/🏪️workspace/🎟️work/🧪️tests/growth.json" with { type: "json" };

test("one paid page grows the middle gap without publishing staged or denied edits", () => {
  const maximum = fixture.maximum, page = 16;
  let capacity = page, gapStart = fixture.cursor, gapCount = 0;
  const slots: (number | undefined)[] = [...fixture.initial];
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE original(position INTEGER PRIMARY KEY, value INTEGER NOT NULL)");
    for (const [index, value] of fixture.initial.entries()) db.run("INSERT INTO original VALUES (?, ?)", [index, value]);
    const read = () => slots.filter(value => value !== undefined);
    const grow = (paid: boolean) => {
      if (!paid) return false;
      const count = Math.min(page, maximum - capacity);
      if (!count) throw Error("capacity exceeded");
      slots.splice(gapStart, 0, ...Array(count).fill(undefined));
      capacity += count;
      gapCount += count;
      return true;
    };
    expect(grow(false)).toBe(false);
    expect(capacity).toBe(page);
    expect(read()).toEqual(fixture.initial);
    expect(grow(true)).toBe(true);
    expect(read()).toEqual(fixture.initial);
    const staged = { slots: [...slots], cancelled: false };
    staged.cancelled = true;
    staged.slots.length = 0;
    const publishCancelled = () => { if (staged.cancelled) throw Error("cancelled"); return staged.slots; };
    expect(publishCancelled).toThrow("cancelled");
    expect(read()).toEqual(fixture.initial);
    expect(gapCount).toBe(page);
    slots[gapStart++] = fixture.replacement;
    gapCount--;
    db.run("UPDATE original SET position = position + 100 WHERE position >= ?", [fixture.cursor]);
    db.run("UPDATE original SET position = position - 99 WHERE position >= 100");
    db.run("INSERT INTO original VALUES (?, ?)", [fixture.cursor, fixture.replacement]);
    const independent = db.query("SELECT value FROM original ORDER BY position").all().map(row => (row as { value: number }).value);
    expect(read()).toEqual(independent);
    expect(read()).toEqual(fixture.expected);
    expect(capacity).toBe(32);
    expect(maximum).toBe(65536);
  } finally { db.close(); }
});
