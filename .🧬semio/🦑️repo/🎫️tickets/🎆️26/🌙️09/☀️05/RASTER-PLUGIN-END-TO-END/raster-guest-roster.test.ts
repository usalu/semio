import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import roster from "./raster-guest-roster.json";
import schema from "./raster-guest-roster.schema.json";

test("Raster guest source witnesses remain aligned with the neutral roster", () => {
  expect(new Ajv2020().compile(schema)(roster)).toBe(true);
  using db = new Database(":memory:");
  const counts = db.query("SELECT count(*) AS total, count(DISTINCT json_extract(value,'$.id')) AS uniqueIds FROM json_each(?)").get(JSON.stringify(roster.witnesses)) as {total:number; uniqueIds:number};
  expect(counts.uniqueIds).toBe(counts.total);
  for (const row of roster.witnesses) {
    const source = readFileSync(row.file, "utf8");
    for (const marker of row.contains) expect(source.includes(marker), row.id + ": " + marker).toBe(true);
    for (const marker of row.excludes ?? []) expect(source.includes(marker), row.id + ": " + marker).toBe(false);
  }
});
