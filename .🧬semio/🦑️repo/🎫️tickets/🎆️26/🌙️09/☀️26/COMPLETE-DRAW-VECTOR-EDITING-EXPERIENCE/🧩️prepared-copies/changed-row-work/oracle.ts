/** 🧮️ Third-party check of the walk counts: SQLite numbers the layer tree in document order; a walk that ends at the last selected layer visits that many. */
import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "../../../../🧫️fixtures/🧮️changed-row-work/🔣️.json" with { type: "json" };

type Select = { readonly first?: number; readonly child?: number; readonly group?: boolean; readonly last?: boolean };

function selection(select: Select, size: number): string[] {
  if (select.first !== undefined) return Array.from({ length: select.first }, (_, index) => `layer-${index}`);
  if (select.child !== undefined) return [`child-${select.child}`];
  return [select.group ? "group" : `layer-${size - 1}`];
}

function walk(size: number, groupChildren: number, ids: readonly string[]): { visited: number; moved: number } {
  const db = new Database(":memory:");
  try {
    db.run("CREATE TABLE layers (id TEXT PRIMARY KEY, parent TEXT, position INTEGER NOT NULL)");
    db.run("CREATE TABLE selected (id TEXT PRIMARY KEY)");
    const layer = db.prepare("INSERT INTO layers VALUES (?1, ?2, ?3)");
    const selected = db.prepare("INSERT INTO selected VALUES (?1)");
    db.transaction(() => {
      for (let row = 0; row < size; row++) layer.run(row === 0 && groupChildren > 0 ? "group" : `layer-${row}`, null, row);
      for (let child = 0; child < groupChildren; child++) layer.run(`child-${child}`, "group", child);
      for (const id of ids) selected.run(id);
    })();
    return db
      .query(
        `WITH RECURSIVE tree(id, place) AS (
           SELECT id, printf('%08d', position) FROM layers WHERE parent IS NULL
           UNION ALL SELECT layers.id, tree.place || '.' || printf('%08d', layers.position) FROM layers JOIN tree ON layers.parent = tree.id
         ), numbered AS (SELECT id, row_number() OVER (ORDER BY place) AS number FROM tree)
         SELECT max(number) AS visited, count(*) AS moved FROM numbered JOIN selected USING (id)`,
      )
      .get() as { visited: number; moved: number };
  } finally {
    db.close();
  }
}

test("SQLite counts the same visited and moved layers", () => {
  for (const size of fixture.sizes)
    for (const row of fixture.cases) {
      const expected = { visited: row.visited === "size" ? size : row.visited, moved: row.moved };
      expect(walk(size, row.groupChildren, selection(row.select, size)), `${row.id} at ${size}`).toEqual(expected as { visited: number; moved: number });
    }
});

test("a handle per root layer of every drawing fits one grant", () => {
  for (const size of fixture.sizes) expect(size * fixture.handleBytes.native).toBeLessThanOrEqual(fixture.grantCopyBytes);
});
