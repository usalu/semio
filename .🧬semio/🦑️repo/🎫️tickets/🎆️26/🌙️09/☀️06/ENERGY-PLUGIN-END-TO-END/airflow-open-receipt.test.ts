import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import fixture from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🚪️natural-file-law/airflow-receipt.json";
import {energyModel} from "./acceptance/files.ts";

test("the bounded receipt surfaces airflow omissions ahead of ordinary notices", () => {
  using db = new Database(":memory:");
  const detail = db.query(`
    with entries as (
      select key as ordinal, value as kind from json_each(?1)
    )
    select kind from entries
    order by (kind = 'ordinary'), ordinal
    limit 8
  `).values(JSON.stringify([...Array(fixture.ordinaryCount).fill("ordinary"), "unsupported method", "invalid rate"]));
  expect(detail).toEqual([["unsupported method"], ["invalid rate"], ...Array(6).fill(["ordinary"])]);

  const naturalFile = readFileSync("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📄️natural-file/🦀️.rs", "utf8");
  expect(naturalFile).toContain('"epjson.infiltration.method-unsupported" | "epjson.infiltration.invalid-rate" => 3');
  expect(naturalFile.match(/summary_in_order\(ordered\(\)/gu)).toHaveLength(4);
});

test("the browser witness starts with an existing zone and schedule", () => {
  const path = energyModel("tests", "fixtures", "bestest-600", "model.epJSON");
  const document = JSON.parse(readFileSync(path, "utf8"));
  const baseline = document[fixture.infiltrationKind][fixture.baselineName];
  expect(document.Zone[baseline.zone_or_zonelist_or_space_or_spacelist_name]).toBeDefined();
  expect(document["Schedule:Constant"][baseline.schedule_name]).toBeDefined();
  expect(baseline.design_flow_rate_calculation_method).toBe("AirChanges/Hour");
  expect(fixture.wallMethod).not.toBe(fixture.allMethod);
});
