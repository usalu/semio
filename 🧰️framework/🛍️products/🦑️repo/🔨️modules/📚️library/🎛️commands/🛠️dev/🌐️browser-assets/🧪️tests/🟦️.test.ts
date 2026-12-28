import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "./🧬️schema.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };
import { browserAssetModeV1, runBrowserAssetStagesV1 } from "../🟦️.ts";

test("browser asset profile and publication order", async () => {
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    for (const row of fixture.cases) {
      const oracle = db.query("select json_array_length(?1)=1 and json_extract(?1,'$[0]') in ('prototype','release') and json_extract(?1,'$[0]')=?2 as accepted").get(JSON.stringify(row.segments), row.actual) as { accepted: number };
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
      if (row.accepted) expect(browserAssetModeV1(row.segments, row.actual)).toBe(row.actual);
      else expect(() => browserAssetModeV1(row.segments, row.actual)).toThrow();
    }
    const order: string[] = [];
    await runBrowserAssetStagesV1("release", { assets: () => { order.push("assets"); }, canvas: async mode => { order.push("canvas:" + mode); } });
    expect(order).toEqual(fixture.order);
    order.length=0;const report=async()=>{order.push("published")};
    await runBrowserAssetStagesV1("release", {assets:()=>{order.push("assets")},canvas:async(mode,forwarded)=>{order.push("canvas:"+mode);expect(forwarded).toBe(report);await forwarded?.({} as never,{} as never)}},report);
    expect(order).toEqual(fixture.forwarded);
    const oracle=db.query("select json_group_array(value) value from json_each(?1)").get(JSON.stringify(order)) as {value:string};expect(JSON.parse(oracle.value)).toEqual(fixture.forwarded);
  } finally { db.close(); }
});

test("failed asset generation does not stage Canvas", async () => {
  const order: string[] = [];
  await expect(runBrowserAssetStagesV1("release", { assets: () => { throw Error("asset failure"); }, canvas: async () => { order.push("canvas"); } })).rejects.toThrow("asset failure");
  expect(order).toEqual([]);
});
