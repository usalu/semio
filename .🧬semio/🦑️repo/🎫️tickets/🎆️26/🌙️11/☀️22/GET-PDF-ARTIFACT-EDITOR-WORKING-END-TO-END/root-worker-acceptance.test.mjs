import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import { registration, route } from "./root-worker-acceptance.mjs";
const require = createRequire(import.meta.url), Ajv = require("ajv");
const read = async name => JSON.parse(await readFile(new URL(name, import.meta.url), "utf8"));
const fixtures = await read("./root-worker-acceptance-cases.json");
const validate = new Ajv({ strict: false }).compile(await read("./root-worker-acceptance.schema.json"));
assert.ok(validate(fixtures), JSON.stringify(validate.errors));
const db = new DatabaseSync(":memory:");
db.exec("create table registration(id text, base text, existing text, owned integer, competing text, expected text); create table request(id text, method text, url text, expected text)");
for (const row of fixtures.registrations) db.prepare("insert into registration values(?,?,?,?,?,?)").run(row.id,row.base,row.existing,row.owned?1:0,JSON.stringify(row.competing),row.expected);
for (const row of fixtures.requests) db.prepare("insert into request values(?,?,?,?)").run(row.id,row.method,row.url,row.expected);
const registrationOracle = db.prepare(`select id, expected, case when base <> '/' then 'unsupported' when exists(select 1 from json_each(competing) where value <> 'https://pdf.example/semio-origin-worker.js') then 'refuse' when existing = 'none' and json_array_length(competing) = 0 then 'register' when owned = 1 and existing = 'https://pdf.example/semio-origin-worker.js' then 'register' else 'refuse' end actual from registration`).all();
const requestOracle = db.prepare(`select id, expected, case when method <> 'GET' or substr(url,1,20) <> 'https://pdf.example/' then 'network' when substr(url,21,22) = '_semio/plugin-modules/' then 'broker' when url in ('https://pdf.example/','https://pdf.example/index.html','https://pdf.example/assets/a.js') then 'static' else 'network' end actual from request`).all();
for (const row of registrationOracle) { assert.equal(row.actual,row.expected,row.id); assert.equal(registration(fixtures.registrations.find(v=>v.id===row.id)),row.expected,row.id); }
for (const row of requestOracle) { assert.equal(row.actual,row.expected,row.id); assert.equal(route(fixtures.requests.find(v=>v.id===row.id)),row.expected,row.id); }
console.log(`AJV schema, SQLite independent oracle and pure decisions: ${registrationOracle.length} registration, ${requestOracle.length} routing cases`);
