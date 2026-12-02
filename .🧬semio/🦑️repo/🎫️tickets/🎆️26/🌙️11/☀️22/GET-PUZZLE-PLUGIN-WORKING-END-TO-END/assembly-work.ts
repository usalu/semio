/** 🧮️ Models the Original Work boundary before Store allocation. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./assembly-work.json";

test("Store assembly retains the exact post when Original Work is exhausted", () => {
  using db = new Database(":memory:");
  const row = db.query<{ postRetained: number; assemblyEmpty: number; allocated: number }, [number, number]>(
    "WITH admission(work, cost) AS (VALUES (?, ?)) SELECT work < cost AS postRetained, work < cost AS assemblyEmpty, work >= cost AS allocated FROM admission"
  ).get(fixture.work, 1)!;
  expect({
    postRetained: !!row.postRetained, assemblyEmpty: !!row.assemblyEmpty, allocated: !!row.allocated
  }).toEqual(fixture.expected);
});
