import { expect, test } from "bun:test";
import { parse } from "protobufjs";
import { resolve } from "node:path";

const root = resolve("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any");
const projection = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection");
const { loadModules, indexModules } = await import(resolve(projection, "🧩️model/🟦️.ts"));
const { renderProtobuf } = await import(resolve(projection, "🛰️protobuf/🟦️.ts"));

test("in-memory DIN mutation projection diagnoses unresolved payload types", () => {
  const modules = loadModules(root);
  const aggregate = modules.find((m: any) => m.id.endsWith("/din16798/mutations.json"));
  expect(aggregate).toBeDefined();
  const branches = structuredClone(aggregate.schema.oneOf);
  const synthetic: any[] = [];
  for (const branch of branches) {
    const [name, payload] = Object.entries<any>(branch.properties)[0];
    if (!payload.$ref) {
      const id = `https://example.test/din16798/${name}.json`;
      synthetic.push({ dir: "", jsonPath: "", id, twins: [], definitions: new Map(), schema: { ...payload, $id: id, title: name } });
      branch.properties[name] = { $ref: id };
    }
  }
  expect(synthetic.map(x => x.schema.title).sort()).toEqual(["ChangeEnvelopePressureTest", "ChangeSiteWind", "ChangeSteadyPressure"]);
  const numbers = Object.fromEntries(branches.map((b: any, i: number) => [Object.keys(b.properties)[0], i + 1]));
  const candidate = { ...aggregate, schema: { ...aggregate.schema, oneOf: branches, "x-semio-protobuf-field-numbers": numbers } };
  const index = indexModules([...modules, ...synthetic]);
  const text = renderProtobuf(candidate, index);
  const parsed = parse(text).root;
  const type = parsed.lookupType("semio.s.norm.din16798.Din16798Mutation");
  expect(type.fieldsArray).toHaveLength(63);
  for (const [name, tag] of Object.entries(numbers)) expect(type.fieldsArray.find(field => field.type === name)?.id).toBe(tag);
  const unresolved: string[] = [];
  for (const field of type.fieldsArray) {
    const payload = parsed.lookupType(`semio.s.norm.din16798.${field.type}`);
    for (const item of payload.fieldsArray) try { item.resolve(); } catch { unresolved.push(`${field.type}.${item.name}:${item.type}`); }
  }
  expect(unresolved).toEqual([
    "ChangeAnnex.newAnnex:AnnexChoice", "InsertZone.zone:ZoneDocument", "InsertVentSystem.vent:VentSystemDocument",
    "ChangeZoneUnoccupiedVentilation.newUnoccupiedVentilation:UnoccupiedVentilation", "ChangeZoneHourlyComfort.newHourlyComfort:HourlyComfortEvidence",
    "ChangeZoneLocalThermalComfort.newLocalThermalComfort:LocalThermalComfortEvidence", "ChangeVentMonthlyFanEvidence.newMonthlyFanEvidence:MonthlyFanEvidence",
    "ChangeVentInspectionEvidence.newInspectionEvidence:VentilationInspectionEvidence",
  ]);
  console.log("Unresolved payload fields", unresolved);
  console.log(text.match(/message Change(?:EnvelopePressureTest|SiteWind|SteadyPressure) \{[^}]*\}/g));
});
