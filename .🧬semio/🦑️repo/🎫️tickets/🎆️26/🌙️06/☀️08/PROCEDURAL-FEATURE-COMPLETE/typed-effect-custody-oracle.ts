import Ajv from "ajv";
import { Database } from "bun:sqlite";
import { strict as assert } from "node:assert";
import schema from "./typed-effect-custody.schema.json";
import fixture from "./typed-effect-custody.json";
const validate = new Ajv({ allErrors:true }).compile(schema);
assert.equal(validate(fixture), true, JSON.stringify(validate.errors));
const db = new Database(":memory:");
const query = db.query(`WITH row AS (SELECT json(?) AS j), fields AS (SELECT json_extract(j,'$.origin.kind') kind, json_extract(j,'$.origin.token.receiver') receiver, json_extract(j,'$.origin.token.operation') op, json_extract(j,'$.origin.token.generation') gen, json_extract(j,'$.origin.token.sequence') seq, json_extract(j,'$.origin.token.attempt') attempt, json_extract(j,'$.page.receiver') pr, json_extract(j,'$.page.operation') po, json_extract(j,'$.page.generation') pg, json_extract(j,'$.page.sequence') ps, json_extract(j,'$.page.attempt') pa, json_extract(j,'$.ack.receiver') ar, json_extract(j,'$.ack.operation') ao, json_extract(j,'$.ack.generation') ag, json_extract(j,'$.ack.sequence') aseq, json_extract(j,'$.ack.attempt') aa, json_extract(j,'$.terminal.receiver') tr, json_extract(j,'$.terminal.operation') top, json_extract(j,'$.terminal.generation') tg, json_extract(j,'$.terminal.outcome') outcome, json_extract(j,'$.delivered') delivered, json_extract(j,'$.retired') retired, json_extract(j,'$.listenerReady') ready FROM row) SELECT CASE WHEN delivered OR retired THEN 'ignore' WHEN kind='independent' THEN CASE WHEN ready THEN 'publish' ELSE 'hold' END WHEN tr=receiver AND top=op AND tg=gen AND outcome IN ('cancel','refuse') THEN 'retire' WHEN pr=receiver AND po=op AND pg=gen AND ps=seq AND pa=attempt AND ar=receiver AND ao=op AND ag=gen AND aseq=seq AND aa=attempt AND tr=receiver AND top=op AND tg=gen AND outcome='success' AND ready THEN 'publish' ELSE 'hold' END AS result FROM fields`);
const max = (1n << 64n) - 1n;
for (const row of fixture.cases) {
  for (const token of [row.origin.kind === "mounted" ? row.origin.token : null, row.page, row.ack, row.terminal]) if (token) for (const key of ["operation", "generation"] as const) assert.ok(BigInt(token[key]) <= max, row.name);
  const actual = (query.get(JSON.stringify(row)) as {result:string}).result;
  assert.equal(actual, row.expected, row.name);
}
const invalid = structuredClone(fixture) as any;
invalid.cases[0].origin = {kind:"mounted",token:{receiver:7,operation:"01",generation:"2",sequence:0,attempt:1}};
assert.equal(validate(invalid), false);
const overflow = structuredClone(fixture) as any; overflow.cases[0].effect.req = "18446744073709551616";
assert.equal(validate(overflow), false);
db.close();
console.log("AJV and SQLite validated proposed effect-custody cases:",fixture.cases.length);
