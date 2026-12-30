import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import expected from "./scoped-browser-downstream.cases.json";
import { scopedBrowserDownstreamV1 } from "./scoped-browser-downstream";

test("scoped browser release keeps canonical prerequisite and mounted ordering", () => {
  const actual = scopedBrowserDownstreamV1();
  using db = new Database(":memory:");
  const oracle = db.query<{same:number}, [string,string]>("SELECT json(?1) = json(?2) AS same");
  expect(oracle.get(JSON.stringify(actual), JSON.stringify(expected))?.same).toBe(1);
  expect(scopedBrowserDownstreamV1("/browser").at(-1)).toEqual([...expected.at(-1)!, "--browser-executable=/browser"]);
});
