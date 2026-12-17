/** 🧊️ Keeps the product producer loadable before workspace dependencies are provisioned. */
import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};

test("product producer loads without its workspace package link", async () => {
  const source = await Bun.file(new URL("../🟦️.ts", import.meta.url)).text();
  const db = new Database(":memory:");
  try { expect((db.query("select instr(?1, ?2) as position").get(source, fixture.forbiddenSpecifier) as {position:number}).position).toBe(0); }
  finally { db.close(); }
  const producer = await import("../🟦️.ts");
  expect(producer.productProducerResourceV1(fixture.directory)).toBe(fixture.resource);
});
