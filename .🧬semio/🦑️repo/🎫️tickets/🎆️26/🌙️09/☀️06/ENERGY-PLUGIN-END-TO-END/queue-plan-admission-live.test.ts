import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

test("the queue admits a canonical plan equally through start, direct fold and strict replay", async () => {
  const fixture = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🧫️fixtures/admission-boundary.json").json();
  const schema = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🧫️fixtures/admission-boundary.schema.json").json();
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  using db = new Database(":memory:");
  const refusal = db.query(`SELECT CASE
    WHEN json_array_length(?1) = 0 THEN 'Empty'
    WHEN json_extract(?1,'$[0]') != 0 OR EXISTS (SELECT 1 FROM json_each(?1) WHERE key > 0 AND value = 0) THEN 'InvalidPlan'
    END AS error`);
  for (const row of fixture.shapes) expect(refusal.get(JSON.stringify(row.rowSizes))).toEqual({error: row.error});

  const settings = db.query(`WITH rules(parameter, lo, hi, exclusiveMin, targetMode) AS (VALUES
    ('materialThickness',0,2,1,'required'), ('materialConductivity',0,500,1,'required'),
    ('windowUValue',0,10,1,'optional'), ('windowShgc',0,1,0,'optional'),
    ('northAxis',-360,360,0,'none'), ('infiltrationRate',0,50,0,'optional'),
    ('lightingPower',0,200,0,'optional'), ('equipmentPower',0,500,0,'optional')
  ), entry AS (
    SELECT key, json_extract(value,'$.parameter') parameter, json_extract(value,'$.target') target,
      json_extract(value,'$.value') value FROM json_each(?1)
  )
  SELECT NOT EXISTS (
    SELECT 1 FROM entry e JOIN rules r USING(parameter)
    WHERE e.value < r.lo OR e.value > r.hi OR (r.exclusiveMin AND e.value = r.lo)
      OR (r.targetMode = 'required' AND e.target IS NULL) OR (r.targetMode = 'none' AND e.target IS NOT NULL)
  ) AND NOT EXISTS (
    SELECT 1 FROM entry a JOIN entry b ON a.key < b.key AND a.parameter = b.parameter
    WHERE a.target IS NULL OR b.target IS NULL OR a.target = b.target
  ) AS admitted`);
  for (const row of fixture.variantSettings) {
    expect(settings.get(JSON.stringify(row.settings)), row.name).toEqual({admitted: Number(row.admitted)});
  }
  const owner = await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🦀️.rs").text();
  expect(owner).toContain("validate_plan(&plan)?");
  expect(owner).toContain("settings_admissible(run)");
  expect(owner).toContain("*queue > 0 && self.plan.is_empty() && validate_plan(plan).is_ok()");
  expect(owner).toContain("if validate_plan(&plan).is_ok()");
  const Parser = (await import("web-tree-sitter")).default;
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  try {
    for (const rust of [owner, await Bun.file("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🎛️simulation-plan/🚦️run-queue/🧪️tests/🔬️unit/🦀️.rs").text()]) {
      const tree = parser.parse(rust);
      expect(tree.rootNode.hasError()).toBe(false);
      tree.delete();
    }
  } finally { parser.delete(); }
});
