import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import law from "./outbox-request-correlation.fixture.json";

const identity = { document: { type: "string", minLength: 1 }, client: { type: "string", minLength: 1 }, session: { type: "string", minLength: 1 }, request: { type: "string", minLength: 1 }, group: { type: "string", minLength: 1 } };
const schema = { type: "object", required: ["cases"], additionalProperties: false, properties: { cases: { type: "array", minItems: 1, items: { type: "object", required: ["name", "frames", "events", "remaining"], additionalProperties: false, properties: { name: { type: "string" }, frames: { type: "array", items: { type: "object", additionalProperties: false, required: [...Object.keys(identity), "owner"], properties: { ...identity, owner: { enum: ["current", "predecessor"] } } } }, events: { type: "array", items: { type: "object", additionalProperties: false, required: [...Object.keys(identity), "outcome"], properties: { ...identity, outcome: { enum: ["accepted", "terminal", "retry"] } } } }, remaining: { type: "array", items: { type: "string" } } } } } } };
const validate = new Ajv().compile(schema); assert(validate(law), JSON.stringify(validate.errors));
const same = (a: Record<string, unknown>, b: Record<string, unknown>, keys: readonly string[]) => keys.every(key => a[key] === b[key]);
const key = ["document", "client", "session", "request", "group"] as const, scope = ["document", "client", "session", "group"] as const;
const db = new Database(":memory:");
db.run("create table f(document text, client text, session text, request text, grp text, owner text, state text, unique(document,client,session,request,grp))");
const insert = db.query("insert into f values(?,?,?,?,?,?,?)");
const update = db.query("update f set state=? where document=? and client=? and session=? and request=? and grp=? and owner=? and state=?");
const stats = db.query("select count(*) as n, count(distinct state) as states, min(state) as state from f where document=? and client=? and session=? and grp=? and owner=?");
const remove = db.query("delete from f where document=? and client=? and session=? and grp=? and owner=?");
for (const row of law.cases) {
  db.run("delete from f");
  let frames = row.frames.map(f => ({ ...f, state: "pending" }));
  for (const f of frames) insert.run(f.document, f.client, f.session, f.request, f.group, f.owner, f.state);
  for (const e of row.events) {
    if (e.outcome === "retry") continue;
    const found = frames.find(f => f.owner === "current" && f.state === "pending" && same(f, e, key));
    if (found) found.state = e.outcome;
    const group = frames.filter(f => f.owner === "current" && same(f, e, scope));
    if (group.length > 0 && group.every(f => f.state === e.outcome)) frames = frames.filter(f => !group.includes(f));
    update.run(e.outcome, e.document, e.client, e.session, e.request, e.group, "current", "pending");
    const s = stats.get(e.document, e.client, e.session, e.group, "current") as { n: number; states: number; state: string };
    if (s.n > 0 && s.states === 1 && s.state !== "pending") remove.run(e.document, e.client, e.session, e.group, "current");
  }
  const expected = [...row.remaining].sort();
  assert.deepEqual(frames.map(f => f.request).sort(), expected, row.name);
  const actual = db.query("select request from f order by request").all() as { request: string }[];
  assert.deepEqual(actual.map(f => f.request), expected, row.name);
}
db.close(); console.log(JSON.stringify({ cases: law.cases.length, oracle: "Ajv and SQLite", productionProtocol: false, predecessorRetirement: false }));
