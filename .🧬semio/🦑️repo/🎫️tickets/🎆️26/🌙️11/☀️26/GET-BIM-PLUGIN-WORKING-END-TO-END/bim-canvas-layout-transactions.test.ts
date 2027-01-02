import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createCanvasLayoutTransactions } from "./bim-canvas-layout-transactions";
import vectors from "./bim-canvas-layout-transactions.vectors.json";

for (const vector of vectors) {
  test(vector.label, () => {
    const database = new Database(":memory:");
    try {
      database.exec("CREATE TABLE pane (id TEXT PRIMARY KEY, incarnation INTEGER NOT NULL, ordering INTEGER NOT NULL)");
      vector.initial.forEach((id, ordering) => database.run("INSERT INTO pane VALUES (?, 0, ?)", [id, ordering]));
      const read = () => (database.query("SELECT id FROM pane ORDER BY ordering").all() as { id: string }[]).map(row => row.id);
      const owner = createCanvasLayoutTransactions<readonly string[]>(vector.initial, layout => layout);
      const original = owner.owner("plan")!;
      const receipts: unknown[] = [];
      const oracle: unknown[] = [];
      let sequence = 0;
      for (const [type, id] of vector.operations) {
        const layout = owner.read();
        if (type === "reverse") {
          database.run("UPDATE pane SET ordering = -ordering");
          owner.replace(layout.toReversed());
        } else if (type === "mount") {
          database.run("INSERT INTO pane SELECT ?, ?, COALESCE(MAX(ordering) + 1, 0) FROM pane", [id, sequence + 1]);
          owner.replace([...layout, id]);
        } else if (type === "remove") {
          database.run("DELETE FROM pane WHERE id = ?", [id]);
          owner.replace(layout.filter(value => value !== id));
        } else {
          const removed = database.run("DELETE FROM pane WHERE id = ? AND (? = 'close' OR incarnation = 0)", [id, type]);
          const current = type === "close-original" ? original : owner.owner(id);
          const receipt = current && owner.close(current, layout => layout.filter(value => value !== id));
          if (receipt) receipts.push([receipt.sequence, receipt.window.windowId, receipt.layout]);
          if (removed.changes) oracle.push([sequence + 1, id, read()]);
        }
        if (layout !== owner.read()) sequence++;
      }
      expect(receipts).toEqual(oracle);
      expect(receipts).toEqual(vector.receipts);
      expect(owner.read()).toEqual(read());
      expect(owner.read()).toEqual(vector.final);
    } finally { database.close(); }
  });
}

test("foreign owners and non-removing updates cannot issue close receipts", () => {
  const first = createCanvasLayoutTransactions(["plan"], state => state);
  const other = createCanvasLayoutTransactions(["plan"], state => state);
  expect(first.close(other.owner("plan")!, () => [])).toBeNull();
  expect(first.close(first.owner("plan")!, state => [...state])).toBeNull();
  expect(first.close(first.owner("plan")!, () => [])?.sequence).toBe(1);
});
