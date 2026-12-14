import { expect, test } from "bun:test";
import fixture from "./edge-query-wire.json" with { type: "json" };
test("edge query framing is fixed and ordered", () => {
  const query = Buffer.from(fixture.query); const pack = Buffer.from(fixture.pack); const spr = Buffer.from(fixture.spr);
  const header = Buffer.alloc(16); header.write("SQE1"); [query.length, pack.length, spr.length].forEach((length, index) => header.writeUInt32BE(length, 4 + 4 * index));
  expect(Buffer.concat([header, query, pack, spr]).toString("hex")).toBe(fixture.hex);
});
