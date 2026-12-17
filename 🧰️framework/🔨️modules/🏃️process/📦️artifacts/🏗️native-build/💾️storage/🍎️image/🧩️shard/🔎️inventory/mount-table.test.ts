import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./mount-table.json" with { type: "json" };
import schema from "./mount-table.schema.json" with { type: "json" };
import { parseNativeImageMountTableV1, readNativeImageMountTableV1 } from "./🟦️.ts";

test("mount inventory follows the portable corpus", async () => {
  expect(new Ajv({ strict: true }).validate(schema, fixture)).toBe(true);
  for (const row of fixture.cases) {
    const oracle = row.output.split("\n").flatMap((line) => {
      const marker = line.indexOf(" on "), close = line.lastIndexOf(" (");
      return marker > 0 && !/\s/u.test(line.slice(0, marker)) && close > marker + 4 && line.endsWith(")") && !/[()]/u.test(line.slice(close + 2, -1)) ? [line.slice(marker + 4, close)] : [];
    });
    expect(oracle).toEqual(row.mounts);
    expect(parseNativeImageMountTableV1(row.output).map((entry) => entry.mountPoint)).toEqual(row.mounts);
    expect(await readNativeImageMountTableV1(async (program, args) => { expect([program, args]).toEqual(["/sbin/mount", []]); return row.output; })).toBe(row.output);
  }
});
