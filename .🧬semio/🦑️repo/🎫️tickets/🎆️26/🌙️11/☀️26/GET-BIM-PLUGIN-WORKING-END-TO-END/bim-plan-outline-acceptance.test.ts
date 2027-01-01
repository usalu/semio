import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { readFile } from "node:fs/promises";
import { planOutlineTargetsV1 } from "./bim-plan-outline-acceptance.ts";
const vectors = JSON.parse(await readFile(new URL("./bim-plan-outline-acceptance.vectors.json", import.meta.url), "utf8"));
for (const row of vectors.cases) test(row.name, () => {
  expect(planOutlineTargetsV1(row.rows, row.walls, row.openings)).toEqual(row.expected);
});

test("SQLite independently agrees with valid mixed-row identity", () => {
  const row = vectors.cases[0];
  const db = new Database(":memory:");
  db.run("CREATE TABLE rows (position INTEGER, id TEXT)");
  db.run("CREATE TABLE kinds (id TEXT, kind TEXT)");
  row.rows.forEach((value: {id:string}, position: number) => db.run("INSERT INTO rows VALUES (?, ?)", [position, value.id]));
  for (const id of row.walls) db.run("INSERT INTO kinds VALUES (?, 'wall')", [id]);
  for (const id of row.openings) db.run("INSERT INTO kinds VALUES (?, 'opening')", [id]);
  const found = db.query("SELECT kind, MIN(position) AS position FROM rows JOIN kinds USING (id) GROUP BY kind").all() as {kind: string; position: number}[];
  expect(Object.fromEntries(found.map(value => [value.kind, value.position]))).toEqual(planOutlineTargetsV1(row.rows, row.walls, row.openings));
  db.close();
});

test("outline return requires focus on its exact drawing surface", async () => {
  const { hasDrawingSurfaceFocusV1 } = await import("./bim-plan-outline-acceptance.ts");
  const dom=new JSDOM('<div id="plan" tabindex="0" data-drawing-surface><ul id="outline" tabindex="0" role="listbox"></ul></div><div id="section" tabindex="0" data-drawing-surface></div><div id="other" tabindex="0"></div>');
  try {
    const { document }=dom.window;
    using oracle=new Database(":memory:");
    const query=oracle.query("select (?1=?2 and ?1 in ('plan','section')) as matched");
    const pageCallback=new Function("return ("+hasDrawingSurfaceFocusV1.toString()+")")() as typeof hasDrawingSurfaceFocusV1;
    for(const row of vectors.focusCases){
      const active=row.active==="body"?document.body:document.getElementById(row.active)!;
      const surface=document.getElementById(row.surface)!;
      active.focus();
      expect(document.activeElement).toBe(active);
      expect(query.get(row.surface,row.active)).toEqual({matched:Number(row.expected)});
      expect(pageCallback(surface)).toBe(row.expected);
    }
  } finally { dom.window.close(); }
});
