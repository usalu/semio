import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json" with { type: "json" };
import { distributionSelectionV1, distributionStaticSiteV1 } from "../../📜️script.ts";

test("distribution selection matches the Original", () => {
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const valid = db.query("select json_array_length(?1)=3 and json_extract(?1,'$[0]') in ('gis2d','gis3d') and json_extract(?1,'$[1]')='react' and json_extract(?1,'$[2]')=?2 and ?3 as accepted").get(JSON.stringify(row.args), row.actual, Number(row.workspace)) as { accepted: number };
      expect(Boolean(valid.accepted)).toBe(row.accepted);
      if (row.accepted) expect(distributionSelectionV1(row.args,row.actual,row.workspace).profile).toBe(row.actual);
      else expect(() => distributionSelectionV1(row.args,row.actual,row.workspace)).toThrow();
    }
  } finally { db.close(); }
});

test("site contributions select a packed static build",()=>{
 using db=new Database(":memory:");
 for(const row of fixture.staticCases){
  const expected=db.query("select case when ?1 then '1' else null end flag").get(Number(row.site)) as {flag:string|null};
  expect(distributionStaticSiteV1(row.site ? {} : undefined) ?? null).toBe(expected.flag);
 }
});
