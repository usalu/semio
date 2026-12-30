import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const subset = join(import.meta.dir, "../../../../..");
const law = JSON.parse(readFileSync(join(subset, "🧪️tests/🧫️fixtures/💡️inferences/🎯️demand/🔣️.json"), "utf8"));
const house = readFileSync(join(subset, "🖼️assets/🏡️house/🗣️.dsl.semio"), "utf8");

test("the kinds a plan window demands never reach the kinds it leaves to the background", () => {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE requires(kind TEXT, parent TEXT)");
    for (const [kind, parents] of Object.entries(law.plan.requires as Record<string, string[]>)) for (const parent of parents) db.run("INSERT INTO requires VALUES(?,?)", [kind, parent]);
    const reached = new Set<string>();
    for (const wanted of [...law.plan.kinds, "view"]) for (const row of db.query("WITH RECURSIVE needed(kind) AS (SELECT ? UNION SELECT requires.parent FROM requires JOIN needed ON requires.kind = needed.kind) SELECT kind FROM needed").all(wanted) as { kind: string }[]) reached.add(row.kind);
    expect(law.plan.untouched.filter((kind: string) => reached.has(kind))).toEqual([]);
  } finally {
    db.close();
  }
});

test("the walls a dragged wall can reach are the walls of its storey within two touches, before or after", () => {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE walls(id TEXT PRIMARY KEY, storey TEXT, x1 REAL, y1 REAL, x2 REAL, y2 REAL)");
    const block = house.slice(house.indexOf("\nwalls={"), house.indexOf("\n}", house.indexOf("\nwalls={")));
    for (const found of block.matchAll(/(w-[a-z0-9-]+)=\{ storey=(\S+)[\s\S]*?axis \{[\s\S]*?start \{\s*x=(\S+) y=(\S+)\s*\}\s*end \{\s*x=(\S+) y=(\S+)/g))
      db.run("INSERT INTO walls VALUES(?,?,?,?,?,?)", [found[1], found[2], Number(found[3]), Number(found[4]), Number(found[5]), Number(found[6])]);
    const [dx, dy] = law.edit.shift;
    db.run("CREATE TABLE states AS SELECT 0 AS state, * FROM walls UNION ALL SELECT 1, id, storey, x1 + CASE WHEN id = ?1 THEN ?2 ELSE 0 END, y1 + CASE WHEN id = ?1 THEN ?3 ELSE 0 END, x2 + CASE WHEN id = ?1 THEN ?2 ELSE 0 END, y2 + CASE WHEN id = ?1 THEN ?3 ELSE 0 END FROM walls", [law.edit.wall, dx, dy]);
    db.exec(`
      CREATE VIEW ends AS SELECT state, id, storey, x1 AS x, y1 AS y FROM states UNION ALL SELECT state, id, storey, x2, y2 FROM states;
      CREATE VIEW feet AS SELECT e.id AS a, w.id AS b, e.x AS x, e.y AS y, w.x1, w.y1, w.x2, w.y2,
        min(1.0, max(0.0, ((e.x - w.x1) * (w.x2 - w.x1) + (e.y - w.y1) * (w.y2 - w.y1)) / ((w.x2 - w.x1) * (w.x2 - w.x1) + (w.y2 - w.y1) * (w.y2 - w.y1)))) AS t
        FROM ends e JOIN states w ON w.state = e.state AND w.storey = e.storey AND w.id <> e.id;
      CREATE VIEW crossing AS SELECT p.id AS a, q.id AS b FROM states p JOIN states q ON q.state = p.state AND q.storey = p.storey AND q.id <> p.id
        WHERE ((p.x2 - p.x1) * (q.y1 - p.y1) - (p.y2 - p.y1) * (q.x1 - p.x1)) * ((p.x2 - p.x1) * (q.y2 - p.y1) - (p.y2 - p.y1) * (q.x2 - p.x1)) < 0
          AND ((q.x2 - q.x1) * (p.y1 - q.y1) - (q.y2 - q.y1) * (p.x1 - q.x1)) * ((q.x2 - q.x1) * (p.y2 - q.y1) - (q.y2 - q.y1) * (p.x2 - q.x1)) < 0;
      CREATE VIEW meets AS SELECT a, b FROM feet WHERE (x1 + t * (x2 - x1) - x) * (x1 + t * (x2 - x1) - x) + (y1 + t * (y2 - y1) - y) * (y1 + t * (y2 - y1) - y) <= 1e-12 UNION SELECT a, b FROM crossing;
      CREATE TABLE touch AS SELECT a, b FROM meets UNION SELECT b, a FROM meets;
    `);
    const column = (sql: string) => (db.query(sql).all(law.edit.wall) as { id: string }[]).map((row) => row.id);
    expect(column("SELECT b AS id FROM touch WHERE a = ?1 ORDER BY b")).toEqual([...law.edit.neighbours].sort());
    expect(column("SELECT ?1 AS id UNION SELECT b FROM touch WHERE a = ?1 UNION SELECT far.b FROM touch near JOIN touch far ON far.a = near.b WHERE near.a = ?1 ORDER BY id")).toEqual([...law.edit.reach].sort());
  } finally {
    db.close();
  }
});

test("the named background and later-opened drawings match the authored house", () => {
  const db = new Database(":memory:");
  try {
    const { shown, later, sheet, sheetViews, schedule } = law.background;
    db.exec("CREATE TABLE drawings(id TEXT PRIMARY KEY, storey TEXT, kind TEXT); CREATE TABLE placements(sheet TEXT, view TEXT); CREATE TABLE schedules(id TEXT PRIMARY KEY)");
    for (const [, id, kind, storey] of house.matchAll(/([a-z0-9-]+)=\{ building=\S+ name="[^"]+" kind=(plan|section|elevation)(?: storey=(\S+))?/gu)) {
      db.run("INSERT INTO drawings VALUES(?,?,?)", [id, storey ?? null, kind]);
    }
    for (const [, target, drawing] of house.matchAll(/vp-[a-z0-9-]+=\{ sheet=(\S+) view=(\S+)/gu)) {
      db.run("INSERT INTO placements VALUES(?,?)", [target, drawing]);
    }
    for (const [, id] of house.matchAll(/(sch-[a-z0-9-]+)=\{ name=/gu)) db.run("INSERT INTO schedules VALUES(?)", [id]);
    const lookup = db.query("SELECT id AS view, storey FROM drawings WHERE id = ? AND kind = 'plan'");
    expect(lookup.get(shown.view)).toEqual(shown);
    expect(lookup.get(later.view)).toEqual(later);
    expect(shown.storey).not.toBe(later.storey);
    const onSheet = db.query("SELECT view FROM placements JOIN drawings ON drawings.id = view WHERE sheet = ? AND kind = 'section' ORDER BY view");
    expect((onSheet.all(sheet) as { view: string }[]).map(row => row.view)).toEqual(sheetViews);
    expect(db.query("SELECT id FROM schedules WHERE id = ?").get(schedule)).toEqual({ id: schedule });
  } finally {
    db.close();
  }
});
