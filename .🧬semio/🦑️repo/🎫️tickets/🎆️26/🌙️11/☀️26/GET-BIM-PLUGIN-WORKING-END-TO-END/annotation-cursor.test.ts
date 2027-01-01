import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./annotation-cursor.vectors.json";

test("bounded annotation turns match SQLite visibility and retain the first visible anchors", () => {
  using db = new Database(":memory:");
  db.exec("create table points(i integer, x real, y real)");
  const insert = db.query("insert into points values (?1, ?2, ?3)");
  fixture.points.forEach(([x, y], i) => insert.run(i, x!, y!));
  const rows = db.query("select i from points where x between ?1 and ?3 and y between ?2 and ?4 order by i limit ?5").all(...fixture.frame, fixture.limit) as {i:number}[];
  expect(rows.map(row => row.i)).toEqual(fixture.expected);
  let cursor = 0, turns = 0;
  const found: number[] = [];
  while (cursor < fixture.points.length && found.length < fixture.limit) {
    const end = Math.min(cursor + fixture.budget, fixture.points.length);
    for (; cursor < end && found.length < fixture.limit; cursor++) {
      const [x,y] = fixture.points[cursor]!;
      if (x! >= fixture.frame[0]! && x! <= fixture.frame[2]! && y! >= fixture.frame[1]! && y! <= fixture.frame[3]!) found.push(cursor);
    }
    turns++;
  }
  expect(found).toEqual(fixture.expected);
  expect(turns).toBe(fixture.turns);
});
