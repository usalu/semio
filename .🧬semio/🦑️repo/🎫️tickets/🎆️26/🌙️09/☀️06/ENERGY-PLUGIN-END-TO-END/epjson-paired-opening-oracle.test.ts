import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {join} from "node:path";
import {ANY} from "./acceptance/model.ts";

const directory = join(ANY, "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🚪️openings");
const laws = await Bun.file(join(directory, "paired-lookup.json")).json();

test("opposite ring edges form the same boundary only under rotation or reversal", () => {
  using db = new Database(":memory:");
  const compare = db.query(`
    WITH fixture AS (SELECT value AS corner, CAST(key AS INTEGER) AS position FROM json_each($vertices)),
    edges AS (
      SELECT MIN(a.corner, b.corner) AS start, MAX(a.corner, b.corner) AS end
      FROM fixture a JOIN fixture b ON b.position = (a.position + 1) % 4
    ),
    boundary(start, end) AS (VALUES (1, 2), (2, 3), (3, 4), (1, 4)),
    missing AS (SELECT * FROM boundary EXCEPT SELECT * FROM edges)
    SELECT EXISTS(SELECT 1 FROM missing) AS differs
  `);
  for (const law of laws) {
    const actual = compare.get({$vertices: JSON.stringify(law.vertices)}) as {differs: number};
    expect(Boolean(actual.differs)).toBe(law.differs);
  }
});

test("the authored reciprocal openings are found with ASCII case-insensitive names", async () => {
  const document = await Bun.file(join(directory, "openings.epJSON")).json();
  const openings = document["FenestrationSurface:Detailed"];
  using db = new Database(":memory:");
  db.exec("CREATE TABLE opening (name TEXT COLLATE NOCASE PRIMARY KEY, peer TEXT COLLATE NOCASE)");
  const insert = db.query("INSERT INTO opening VALUES (?, ?)");
  for (const [name, fields] of Object.entries(openings as Record<string, {outside_boundary_condition_object?: string}>)) {
    insert.run(name, fields.outside_boundary_condition_object?.toUpperCase() ?? null);
  }
  expect(db.query(`
    SELECT a.name FROM opening a JOIN opening b ON a.peer = b.name AND b.peer = a.name ORDER BY a.name
  `).values()).toEqual([["Inner Door"], ["Inner Door (other side)"], ["Inner Window"], ["Inner Window (other side)"]]);
});
