import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "../projection-rows.json";

test("SQLite resolves physical row and cell order for each worksheet window", () => {
  using db = new Database(":memory:");
  const query = db.query(`WITH RECURSIVE rows(i,r,cells) AS (
    SELECT CAST(key AS INTEGER),coalesce(json_extract(value,'$.row'),1),json_extract(value,'$.cells') FROM json_each(?1,'$.physical') WHERE key=0
    UNION ALL SELECT rows.i+1,coalesce(json_extract(next.value,'$.row'),rows.r+1),json_extract(next.value,'$.cells') FROM rows JOIN json_each(?1,'$.physical') AS next ON next.key=rows.i+1
  ), cells(ri,ci,r,c,v,source) AS (
    SELECT i,0,r,coalesce(json_extract(cells,'$[0].col'),0),json_extract(cells,'$[0].value'),cells FROM rows WHERE json_array_length(cells)>0
    UNION ALL SELECT ri,ci+1,r,coalesce(json_extract(source,'$['||(ci+1)||'].col'),c+1),json_extract(source,'$['||(ci+1)||'].value'),source FROM cells WHERE ci+1<json_array_length(source)
  ), first_cells AS (SELECT *,row_number() OVER (PARTITION BY r,c ORDER BY ri,ci) AS n FROM cells)
  SELECT r,v FROM first_cells WHERE n=1 AND r>?2 AND r<=?3 AND c>=?4 AND c<?5 ORDER BY ri,ci`);
  for (const window of fixture.windows) {
    const rows = query.all(JSON.stringify(fixture),window.start,window.end,window.columns[0],window.columns[1]) as {r:number;v:number}[];
    expect(rows.map(row => row.r)).toEqual(window.rows);
    expect(rows.map(row => row.v)).toEqual(window.values);
  }
});
