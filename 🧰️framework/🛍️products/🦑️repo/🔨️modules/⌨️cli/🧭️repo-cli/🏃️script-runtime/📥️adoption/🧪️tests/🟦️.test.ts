import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("offline runtime qualification agrees with the independent SHA-256 oracle", () => {
 expect(new Ajv({strict: true}).compile(schema)(fixture)).toBe(true);
 for (const row of fixture.cases) {
  const digest = createHash("sha256").update(row.payload).digest("hex");
  const valid = row.archive === fixture.pinnedArchive && row.executable === digest
   && (row.bytes === 0 || row.bytes === Buffer.byteLength(row.payload));
  expect(valid, row.name).toBe(row.expected !== "invalid");
 }
});
