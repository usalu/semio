import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/🧬️schema/🔣️.json" with { type: "json" };
import catalog from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json" with { type: "json" };
import runtime from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🗜️runtime/🔣️.json" with { type: "json" };
import help from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/📖️help/🗜️runtime/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

test("report names and help agree across authored and compact catalogues", () => {
  const cases = [["graph.json",true],["a.json",true],["a_b-9.x.json",true],["a".repeat(64)+".json",true],["a".repeat(65)+".json",false],["/tmp/graph.json",false],["../graph.json",false],[".json",false],["_a.json",false],["é.json",false],["graph.JSON",false]] as const;
  const ajv = new Ajv({ strict: false }).compile(schema);
  using db = new Database(":memory:");
  const oracle = db.query<{valid:number}, [string]>(`SELECT length(?1) BETWEEN 6 AND 69 AND substr(?1,-5) = '.json' AND substr(?1,1,1) GLOB '[A-Za-z0-9]' AND substr(?1,1,length(?1)-5) NOT GLOB '*[^A-Za-z0-9._-]*' AS valid`);
  for (const [name, valid] of cases) {
    expect(validateJsonSchemaSubset(schema,name).length === 0).toBe(valid);
    expect(ajv(name)).toBe(valid);
    expect(Boolean(oracle.get(name)?.valid)).toBe(valid);
  }
  const flag = (rows: readonly {name:string}[]) => rows.find(row => row.name === "--file");
  expect(flag(runtime.flags)).toEqual(flag(catalog.flags));
  expect(flag(help.flags)).toEqual(flag(catalog.flags));
  expect(flag(catalog.flags)).toMatchObject({valueName:"name.json"});
});
