import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import Parser from "web-tree-sitter";
import ts from "typescript";
import { applyPatch, parsePatch } from "diff";
import { readFileSync } from "node:fs";
import { buildWallModelOverlay } from "./wall-model-stage";
import fixture from "./wall-model.fixture.json";
import fixtureSchema from "./wall-model.schema.json";

const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const expected = fixture.methods.map(method => method.value);
const overlay = buildWallModelOverlay();
const get = (path: string) => {
  const result = overlay.get(base + path);
  if (!result) throw Error(path);
  return result;
};

test("all authored schema enums append the same fifth value", () => {
  expect(new Ajv({ strict: false }).validate(fixtureSchema, fixture)).toBe(true);
  expect(fixture.methods.map(method => method.ordinal)).toEqual([0, 1, 2, 3, 4]);
  for (const method of fixture.methods) expect(method.value.replace(/([a-z])([A-Z])/g, "$1-$2").toLowerCase()).toBe(method.tag);
  const snapshot = JSON.parse(get("🧬️schema/📸️snapshot/⚡️model/🔣️.json").after);
  const delta = JSON.parse(get("🧬️schema/🔺️diff/🧊️reference/🔣️.json").after);
  const create = JSON.parse(get("🧬️schema/🧬️mutations/💨️infiltration/💨️create/🧬️schema/🔣️.json").after);
  const change = JSON.parse(get("🧬️schema/🧬️mutations/💨️infiltration/🔬️change-method/🧬️schema/🔣️.json").after);
  const enums = [snapshot.$defs.Infiltration.properties.method, delta.$defs.Infiltration.properties.method,
    delta.$defs.InfiltrationPatch.properties.method, create.properties.method, change.properties.newMethod];
  const ajv = new Ajv({ strict: false });
  for (const schema of enums) {
    expect(schema.enum).toEqual(expected);
    const validate = ajv.compile(schema);
    for (const value of expected) expect(validate(value)).toBe(true);
    expect(validate("perExteriorWallArea")).toBe(false);
  }
  for (const schema of [create.properties.method, change.properties.newMethod]) {
    expect(schema["x-semio-ui"].options.PerExteriorWallArea).toEqual(fixture.label);
  }
});

test("actual staged SQLite table preserves the shared magnitude and existing methods", () => {
  const sql = get("🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql");
  expect(sql.after.replace("'WindAndStack','PerExteriorWallArea'", "'WindAndStack'")).toBe(sql.before);
  const db = new Database(":memory:");
  try {
    db.exec(sql.after);
    const columns = db.query("PRAGMA table_info(energy_infiltration)").all() as { name: string; type: string }[];
    const insert = db.query(`INSERT INTO energy_infiltration (${columns.map(c => c.name).join(",")}) VALUES (${columns.map(() => "?").join(",")})`);
    for (const [index, method] of expected.entries()) {
      const row = columns.map(c => c.name === "id" ? index + 1 : c.name === "method" ? method :
        c.name === "flow_per_exterior_area_m3_s_m2" ? fixture.sharedMagnitude : c.type === "TEXT" ? "finite" : 0);
      insert.run(...row);
    }
    const rows = db.query("SELECT method, flow_per_exterior_area_m3_s_m2 AS rate FROM energy_infiltration ORDER BY id").all() as { method: string; rate: number }[];
    expect(rows.map(row => row.method)).toEqual(expected);
    expect(rows.every(row => row.rate === fixture.sharedMagnitude)).toBe(true);
    const invalid = columns.map(c => c.name === "id" ? 999 : c.name === "method" ? "Unknown" : c.type === "TEXT" ? "finite" : 0);
    expect(() => insert.run(...invalid)).toThrow();
    const air = db.query("INSERT INTO energy_outdoor_air_system VALUES (?, 1, 0, 0, 0, 0.1, ?, 0, 'finite')");
    air.run(1, Number(fixture.booleans[0])); air.run(2, Number(fixture.booleans[1]));
    expect((db.query("SELECT economizer_enabled AS value FROM energy_outdoor_air_system ORDER BY id").all() as { value: number }[]).map(row => row.value)).toEqual([0, 1]);
    expect(() => air.run(3, fixture.invalidBoolean)).toThrow();
  } finally { db.close(); }
});

test("the overlay is exact, syntax-valid, and the enum ordinal is append-only", async () => {
  const patch = readFileSync(new URL("./🗑️generated/wall-model/changes.patch", import.meta.url), "utf8");
  const parsed = parsePatch(patch);
  expect(parsed.length).toBe(overlay.size);
  for (const section of parsed) {
    const path = section.newFileName!.startsWith("b/") ? section.newFileName!.slice(2) : section.newFileName!;
    const entry = overlay.get(path);
    expect(entry).toBeDefined();
    expect(applyPatch(entry!.before, section, { fuzzFactor: 0 })).toBe(entry!.after);
  }
  await Parser.init();
  const parser = new Parser();
  parser.setLanguage(await Parser.Language.load(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm").replace(/^file:\/\//, "")));
  for (const [path, entry] of overlay) {
    if (path.endsWith(".rs")) expect(parser.parse(entry.after).rootNode.hasError()).toBe(false);
    if (path.endsWith(".ts")) expect(ts.createSourceFile(path, entry.after, ts.ScriptTarget.Latest, true).parseDiagnostics).toHaveLength(0);
  }
  const engine = readFileSync("✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/🔄️air_exchange/🦀️.rs", "utf8");
  const body = engine.match(/pub enum InfiltrationMethod\s*\{([^}]*)\}/)?.[1];
  expect(body).toBeDefined();
  const names = body!.split(",").map(x => x.trim()).filter(Boolean);
  expect(names.slice(0, 4)).toEqual(expected.slice(0, 4));
  expect(names.length === 4 || (names.length === 5 && names[4] === expected[4])).toBe(true);
  const emitter = readFileSync("🧰️framework/🔨️modules/🗣️dsl/🧬️schema/✨️derive/🚦️emitters/🦀️.rs", "utf8");
  expect(emitter.includes("data.variants.iter().enumerate()")).toBe(true);
  expect(emitter.includes("to_kebab(&variant_ident.to_string())")).toBe(true);
});
