import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import cases from "./connected-overlay-preflight.json";
import { preflightConnectedOverlayV1 } from "./connected-overlay-preflight.ts";

test("retained catalog checks the actual overlay before native work", async () => {
 const db = new Database(":memory:");
 try {
  for (const row of cases) {
   const steps: string[] = [];
   const step = async (name: string) => { steps.push(name); if (row.fail === name) throw Error(name); };
   try { await preflightConnectedOverlayV1(row.retained, () => step("rows"), () => step("overlay")); await step("native"); } catch (error) { expect((error as Error).message).toBe(row.fail!); }
   expect(steps).toEqual(row.steps);
   const actual = db.query("select json_group_array(value) as value from json_each(?1)").get(JSON.stringify(steps)) as { value: string };
   expect(JSON.parse(actual.value)).toEqual(row.steps);
  }
 } finally { db.close(); }
});
