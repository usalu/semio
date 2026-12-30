import { readFileSync } from "node:fs";
import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/";
const read = path => JSON.parse(readFileSync(root + path, "utf8"));
const hop = read("⏱️hop-trace/🧫️timeline.json"), labels = read("⏱️command-stall/localized.json"), viewport = read("🧩️block-list-presentation/viewport.json"), life = read("🎯️requested-utility/lifetime.json");
const ajv = new Ajv();
const valid = ajv.compile({ type: "object", required: ["switches"], properties: { switches: { type: "array", minItems: 8, items: { type: "object", required: ["hop","general","enabled"], properties: { hop: { type: ["string","null"] }, general: { type: ["string","null"] }, enabled: { type: "boolean" } }, additionalProperties: false } } }, additionalProperties: false });
assert.equal(valid(hop), true, JSON.stringify(valid.errors));
const db = new Database(":memory:");
try {
 const switchCase = db.query("SELECT lower(trim(coalesce(?1,\"\"))) IN (\"1\",\"true\",\"on\",\"yes\") OR lower(trim(coalesce(?2,\"\"))) IN (\"1\",\"true\",\"on\",\"yes\") AS enabled");
 for (const row of hop.switches) assert.equal(Boolean(switchCase.get(row.hop,row.general).enabled),row.enabled);
 for (const row of viewport.delivery) assert.equal(Boolean(db.query("SELECT ?1=?2 AS same").get(row.start,row.end).same),row.delivered);
 assert.equal(viewport.delivery.length,6); assert.equal(new Set(viewport.delivery.map(r=>r.input)).size,3);
 const sql = `WITH raw AS (SELECT CAST(key AS INTEGER) n,json_extract(value,"$[0]") state,json_extract(value,"$[1]") rev,json_extract(value,"$[2]") utility FROM json_each(?1)), epoch AS (SELECT *,sum(state="retired") OVER (ORDER BY n) generation FROM raw), mounted AS (SELECT *,lag(rev) OVER (PARTITION BY generation ORDER BY n) previous FROM epoch WHERE state="mounted") SELECT utility FROM mounted WHERE previous IS NOT NULL AND rev>previous ORDER BY n`;
 assert.deepEqual(db.query(sql).all(JSON.stringify(life.events)).map(x=>x.utility),life.writes);
 assert.deepEqual(labels.messages.map(x=>x.locale),["en-US","de-DE"]);
 assert.equal(new Intl.NumberFormat("en-US").format(labels.seconds),"1,250");
 assert.equal(new Intl.NumberFormat("de-DE").format(labels.seconds),"1.250");
 console.log("Ajv shape, SQLite switch/held-input/lifetime and Intl language vectors passed");
} finally { db.close(); }
