import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import rows from "./metadata-route.json" with { type: "json" };
import contract from "../🧬️schema/metadata-light.json" with { type: "json" };

test("metadata route vectors are closed and meet the independent SQLite fence", () => {
 const schema = { type:"array", minItems:1, items:{ type:"object", additionalProperties:false, required:["name","args","light"], properties:{ name:{type:"string",minLength:1}, args:{type:"array",minItems:1,items:{type:"string"}}, light:{type:"boolean"} } } };
 const ajv = new Ajv();
 expect(ajv.validateSchema(contract)).toBe(true);
 expect(ajv.validate(schema, rows)).toBe(true);
 const route = contract.const;
 const db = new Database(":memory:");
 try {
  const query = db.query("SELECT ?1='metadata' AND ?2=1 AND (?3=1 OR (?4=1 AND ?5=1)) AND ?6=1 AS light");
  for (const row of rows) {
   let i = 1, legal = true; const flags = new Set<string>();
   while (i < row.args.length) {
    const token = row.args[i++], split = token.indexOf("="), name = split < 0 ? token : token.slice(0,split);
    let value = split < 0 ? undefined : token.slice(split+1);
    if (flags.has(name)) legal = false; flags.add(name);
    if (route.switches.includes(name)) { if(value !== undefined) legal = false; }
    else if(route.valueFlags.includes(name)) { if(value === undefined) value = row.args[i++]; if(!value || value.startsWith("-") || (name === "--format-version" && value !== route.formatVersion)) legal = false; }
    else legal = false;
   }
   const value = query.get(row.args[0],Number(flags.has(route.requiredFlag)),Number(flags.has("--frozen")),Number(flags.has("--locked")),Number(flags.has("--offline")),Number(legal)) as {light:number};
   expect(Boolean(value.light),row.name).toBe(row.light);
  }
 } finally { db.close(); }
});
