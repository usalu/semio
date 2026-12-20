import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { exportSqliteDatabase, importSqliteDatabase } from "@semio-tech/framework/io/sqlite-snapshot";
import artifact from "../../../../🧬️schema/🔣️.json" with { type: "json" };
import { parseProcess3dMeasure, parseProcess3dMeasureRecipe } from "../../../../🧬️schema/📸️snapshot/🟦️.ts";
import { process3dSnapshotFromSqliteDatabase, process3dSnapshotToSqliteDatabase } from "../🟦️.ts";
import { process3dSqliteFixture } from "./🧰️support/🟦️.ts";

type Shape = { $ref?: string; oneOf?: Shape[]; const?: unknown; enum?: unknown[]; type?: string; required?: string[]; properties?: Record<string, Shape>; items?: Shape; minItems?: number; maxItems?: number };
const definitions = artifact.$defs as Record<string, Shape>;
const word = { bits: 0x8000000000000000n };
function sample(shape: Shape, variation: number): unknown {
  if (shape.$ref) return sample(definitions[shape.$ref.slice("#/$defs/".length)]!, variation);
  if (shape.oneOf) return sample(shape.oneOf[variation % shape.oneOf.length]!, variation);
  if (shape.const !== undefined) return shape.const;
  if (shape.enum) return shape.enum[variation % shape.enum.length];
  if (shape.type === "number") return word;
  if (shape.type === "boolean") return true;
  if (shape.type === "string") return "fixture";
  if (shape.type === "array") return Array.from({ length: shape.minItems ?? shape.maxItems ?? 0 }, () => sample(shape.items!, variation));
  if (shape.type === "object") return Object.fromEntries((shape.required ?? []).map(key => [key, sample(shape.properties![key]!, variation) ]));
  throw Error("Missing sample schema");
}

test("every declared Process recipe and measure survives relational SQLite", async () => {
  const fixture = process3dSqliteFixture("8000000000000000");
  const recipes = definitions.Process3dMeasureRecipe!.oneOf!.flatMap(shape => [0, 1, 2, 3].map(variation => parseProcess3dMeasureRecipe(sample(shape, variation))));
  const measures = definitions.Process3dMeasure!.oneOf!.flatMap(shape => [0, 1, 2, 3].map(variation => parseProcess3dMeasure(sample(shape, variation))));
  expect(recipes).toHaveLength(200);
  expect(measures).toHaveLength(184);
  const prototype = fixture.workshop.machines[0]!.capabilities[0]!;
  fixture.workshop.machines[0]!.capabilities = recipes.map(recipe => ({ ...prototype, recipe }));
  fixture.stepPayloads = measures.map((measure, index) => ({ id: `step-${index}`, label: "step", input: "stock", enabled: true, measure }));
  const database = await process3dSnapshotToSqliteDatabase(fixture);
  const sqlite = Database.deserialize(await exportSqliteDatabase(database), { safeIntegers: true });
  try {
    expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);
    const result = await process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()));
    expect(result.workshop.machines[0]!.capabilities.map(row => row.recipe)).toEqual(recipes);
    expect(result.stepPayloads.map(row => row.measure)).toEqual(measures);
  } finally { sqlite.close(); }
});
