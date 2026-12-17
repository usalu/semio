import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const root = "🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record";
const fixtureText = readFileSync(root + "/🧪️tests/🧫️fixtures/capture.json", "utf8");
const fixture = JSON.parse(fixtureText);
const schema = JSON.parse(readFileSync(root + "/🧬️schema/🔣️.json", "utf8"));
const validate = new Ajv({ strict: true }).compile({ $ref: "#/definitions/Record", definitions: schema.definitions });
const base = { version: 1, id: "capture-fixture", command: "repo fixture", pid: 1, startedAtMs: 1, state: "running" };
const sql = `
WITH observations AS (
 SELECT json_extract(c.value,'$.name') AS name, stream.key AS stream,
        json_extract(stream.value,'$.route') AS route,
        json_extract(stream.value,'$.end') AS finish,
        json_extract(stream.value,'$.loss') AS loss
 FROM json_each(?1,'$.cases') c, json_each(c.value) stream
 WHERE stream.key IN ('stdout','stderr')
)
SELECT name, stream, route, CASE
 WHEN route IN ('inherited','process-writer') OR loss IS NOT NULL OR finish='relay-error' THEN 'partial'
 WHEN finish='eof' THEN 'complete'
 WHEN route='supervisor-pipe' AND finish IS NULL THEN 'pending'
 ELSE 'unknown' END AS completeness,
 CASE route WHEN 'inherited' THEN 'inherited' WHEN 'process-writer' THEN 'child-bypass'
 WHEN 'supervisor-pipe' THEN coalesce(loss, nullif(finish,'eof')) END AS reason
FROM observations
`;
const db = new Database(":memory:");
try {
  const rows = db.query(sql).all(fixtureText) as { name: string; stream: string; route: string; completeness: string; reason: string | null }[];
  if (rows.length !== fixture.cases.length * 2 || !validate(base)) throw Error("Incomplete neutral fixtures");
  for (const sample of fixture.cases) {
    if (!validate({ ...base, capture: sample.expected })) throw Error(JSON.stringify(validate.errors));
    for (const name of ["stdout", "stderr"]) {
      const row = rows.find((value) => value.name === sample.name && value.stream === name)!;
      const expected = sample.expected[name];
      if (row.route !== expected.route || row.completeness !== expected.completeness || row.reason !== (expected.reason ?? null)) {
        throw Error(JSON.stringify({ row, expected }));
      }
    }
  }
  const rejected = [
    { route: "inherited", completeness: "complete" },
    { route: "process-writer", completeness: "complete" },
    { route: "supervisor-pipe", completeness: "complete", reason: "limit" },
    { route: "supervisor-pipe", completeness: "partial" },
    { route: "supervisor-pipe", completeness: "unknown", reason: "child-bypass" },
    { route: "supervisor-pipe", completeness: "pending", unexpected: true },
  ];
  for (const value of rejected) {
    if (validate({ ...base, capture: { stdout: value, stderr: fixture.cases[0].expected.stderr } })) {
      throw Error("Schema accepted an impossible capture state");
    }
  }
  if (validate({ ...base, capture: { stdout: fixture.cases[0].expected.stdout } })) throw Error("Schema accepted a missing stream");
  console.log(`SQLite agreed on ${rows.length} stream facts and Ajv rejected ${rejected.length + 1} impossible records.`);
} finally {
  db.close();
}
