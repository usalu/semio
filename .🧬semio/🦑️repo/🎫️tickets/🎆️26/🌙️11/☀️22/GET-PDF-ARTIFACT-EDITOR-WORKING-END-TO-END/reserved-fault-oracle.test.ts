import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { resolve } from "node:path";
import Ajv from "ajv";

test("reserved refusal expects one fault terminal and no successful terminal", async () => {
 const path = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🧷️composed-checkpoint-commit/reserved-fault.json");
 const fixture = await Bun.file(path).json(), db = new Database(":memory:");
 try {
  expect(new Ajv().validate(await Bun.file(path.replace(/\.json$/, ".schema.json")).json(), fixture)).toBe(true);
  const row = db.query("select json_extract(?1,'$.code') as code, json_extract(?1,'$.faultPages') as faults, json_extract(?1,'$.successCompletions') as successes").get(JSON.stringify(fixture));
  expect(row).toEqual({code:"interaction.window-without-selection",faults:1,successes:0});
  for (const boundary of fixture.bounds) {
   const fault = {origin:"framework",code:"fixture",severity:"error",message:"x".repeat(boundary.messageBytes),scope:{},retainedProgress:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},retryable:false};
   const encoded = JSON.stringify(fault);
   const measured = db.query("select length(cast(?1 as blob)) as bytes").get(encoded) as {bytes:number};
   expect(measured.bytes).toBe(boundary.wireBytes);
   expect(measured.bytes <= 480 ? fault.code : "interactive-job.fault-capacity").toBe(boundary.code);
  }
  const nested = "[".repeat(fixture.domainDepth) + "null" + "]".repeat(fixture.domainDepth);
  expect(db.query("select count(*) as depth from json_tree(?1) where type = 'array'").get(nested)).toEqual({depth:65});
 } finally { db.close(); }
});
