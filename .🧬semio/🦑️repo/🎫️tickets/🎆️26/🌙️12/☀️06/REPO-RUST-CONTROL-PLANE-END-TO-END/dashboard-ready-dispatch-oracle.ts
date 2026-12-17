import { readFileSync } from "node:fs";
import { Database } from "bun:sqlite";
import Ajv from "ajv";

const root = process.argv[2] ?? "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal";
const tests = root + "/🧪️tests/🔬️unit/🔗️open-ready";
const text = readFileSync(tests + "/ready-dispatch.json", "utf8");
const fixture = JSON.parse(text);
const schema = JSON.parse(readFileSync(tests + "/ready-dispatch.schema.json", "utf8"));
const validate = new Ajv({ strict: true }).compile(schema);
if (!validate(fixture)) throw Error(JSON.stringify(validate.errors));
const loop = readFileSync(root + "/🦀️.rs", "utf8");
if (!(loop.indexOf("dash.handle(tui, event)") < loop.indexOf("dash.poll_daemon(tui")
    && loop.indexOf("dash.poll_daemon(tui") < loop.indexOf("dash.begin_open_ready("))) throw Error("event-loop order changed");
const old = readFileSync(root + "/🪟️windows/🦀️.rs", "utf8").includes("OpenReady(String)");
const db = new Database(":memory:");
const query = `
WITH cases AS (
 SELECT json_extract(source.value,'$.name') AS name,
  json_extract(?1,'$.initial') AS initial,
  json_extract(source.value,'$.opens') AS expected,
  coalesce((SELECT change.value FROM json_each(source.value,'$.changes') AS change
   WHERE json_extract(change.value,'$.id') = json_extract(?1,'$.sessionId')
   ORDER BY change.key DESC LIMIT 1), json_object('session',json_extract(?1,'$.initial'))) AS latest
 FROM json_each(?1,'$.cases') AS source
)
SELECT name, expected, CASE WHEN ?2 THEN json_extract(initial,'$.ready')
 WHEN json_extract(latest,'$.session.status')='running'
  AND json_extract(latest,'$.session.pid')=json_extract(initial,'$.pid')
  AND json_extract(latest,'$.session.startedMs')=json_extract(initial,'$.startedMs')
  AND json_extract(latest,'$.session.ready')=json_extract(initial,'$.ready')
 THEN json_extract(initial,'$.ready') END AS proposed
FROM cases`;
try {
  const rows = db.query(query).all(text, old ? 1 : 0) as { name: string; expected: string | null; proposed: string | null }[];
  const mismatches = rows.filter((row) => row.expected !== row.proposed).map((row) => row.name);
  if (mismatches.length) throw Error(JSON.stringify(mismatches));
  console.log(`Ajv and SQLite verified ${rows.length} queued readiness transitions.`);
} finally { db.close(); }
