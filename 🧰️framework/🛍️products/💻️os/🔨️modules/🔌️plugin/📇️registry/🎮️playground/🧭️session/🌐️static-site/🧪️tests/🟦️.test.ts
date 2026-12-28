import { test, expect } from "bun:test";
import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { resolveLocalSiteClosureV1, type LocalSiteClosureV1 } from "../🟦️.ts";
import siteSchema from "../🔣️.json" with { type: "json" };
import schema from "./🧬️.json" with { type: "json" };
import fixture from "./🔣️.json" with { type: "json" };

test("local site admits precisely the authored closure and verified topic owners", () => {
  const ajv = new Ajv({ strict: false }).addSchema(siteSchema, "local-site");
  expect(ajv.validate(schema, fixture)).toBe(true);
  const db = new Database(":memory:");
  try {
    const expected = db.query(`with recursive edges(a,b) as (
      select json_extract(c.value,'$.pluginId'), d.value from json_each(?1,'$.verified') c, json_each(c.value,'$.dependsOn') d
      union select json_extract(c.value,'$.pluginId'), json_extract(p.value,'$.pluginId') from json_each(?1,'$.verified') c, json_each(c.value,'$.consumes') t, json_each(?1,'$.verified') p, json_each(p.value,'$.contributes') v where t.value=v.value
    ), selected(id) as (select json_extract(?1,'$.playground.pluginId') union select edges.b from edges join selected on edges.a=selected.id) select id from selected order by id`).all(JSON.stringify(fixture.base)) as { id:string }[];
    for (const row of fixture.cases) {
      const value = structuredClone(fixture.base) as any;
      if (row.mutation === "missing") { value.declared = value.declared.filter((id:string)=>id!=="beta"); value.verified = value.verified.filter((entry:any)=>entry.pluginId!=="beta"); }
      if (row.mutation === "changed") value.verified[0].dependsOn = [];
      if (row.mutation === "no-provider") value.verified[2].contributes = [];
      if (row.mutation === "two-providers") value.verified[1].contributes = ["mesh"];
      if (row.mutation === "authored-providers") value.source[1].contributes = value.verified[1].contributes = ["mesh"];
      if (row.mutation === "omitted-provider") value.source.push({pluginId:"delta",dependsOn:[],consumes:[],contributes:["mesh"]});
      if (row.mutation === "unscoped-host") { delete value.playground.app; value.source[0].host=true; value.verified[0].host=true; }
      if (row.mutation === "extra") { value.declared.push("delta"); value.source.push({pluginId:"delta",dependsOn:[],consumes:[],contributes:[]}); value.verified.push({pluginId:"delta",dependsOn:[],consumes:[],contributes:[]}); }
      if (row.mutation === "hub") value.hubUrl = "https://example.test";
      if (row.valid) expect(resolveLocalSiteClosureV1(value as LocalSiteClosureV1), row.id).toEqual(expected.map(row=>row.id));
      else expect(() => resolveLocalSiteClosureV1(value as LocalSiteClosureV1), row.id).toThrow();
    }
  } finally { db.close(); }
});
