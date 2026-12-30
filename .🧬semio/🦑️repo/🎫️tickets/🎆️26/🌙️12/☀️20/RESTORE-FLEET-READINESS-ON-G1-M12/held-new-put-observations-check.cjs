const assert = require("node:assert/strict");
const {readFileSync} = require("node:fs");
const {join, resolve} = require("node:path");
const {isDeepStrictEqual: same} = require("node:util");
const Ajv = require("ajv");

const base = join(__dirname, "🗑️generated", "queue-custody-0937");
const read = path => JSON.parse(readFileSync(path, "utf8"));
const live = read(join(base, "new-put-later-events-1053.json"));
const historical = read(join(base, "new-put-historical-snapshot-1055.json"));
const contract = read(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/📒️journal/🧬️schema/🔣️.json"));
const ajv = new Ajv({strict:false});
const checkEvent = ajv.compile({definitions:contract.definitions,$ref:"#/definitions/Event"});
const checkManifest = ajv.compile({definitions:contract.definitions,$ref:"#/definitions/ManifestEntry"});

function projection(row) {
 if (row === null) return null;
 const {operation, sha256, bytes, executable, target} = row;
 if (operation === "put") return {operation, sha256, bytes, executable};
 if (operation === "link") return {operation, target};
 return {operation};
}

assert.equal(live.summary.authoritativeCut, false);
assert.equal(historical.authoritativeCut, false);
assert.equal(Object.keys(live.contexts).length, 1047);
assert.equal(Object.keys(historical.rows).length, 1047);
const totals = {};
const count = name => totals[name] = (totals[name] ?? 0) + 1;
let observedEvents = 0;
for (const [path, {working, heldQueue, heldRegister}] of Object.entries(live.contexts)) {
 assert(Object.hasOwn(historical.rows, path));
 const archived = historical.rows[path];
 if (archived !== null) assert(checkManifest(archived), JSON.stringify(checkManifest.errors));
 const queueMatch = same(working, heldQueue), registerMatch = same(working, heldRegister);
 count(queueMatch ? registerMatch ? "matches-both" : "matches-queue" : registerMatch ? "matches-register" : "working-distinct");
 if (heldRegister === null) count("no-held-register");
 const previous = projection(archived);
 if (previous === null) count("historical-absent");
 if (same(previous, working)) count("historical-matches-working");
 if (same(previous, heldQueue)) count("historical-matches-queue");
 const events = live.events[path] ?? [];
 const relations = new Set();
 for (const {origin,event} of events) {
  assert(checkEvent(event), JSON.stringify(checkEvent.errors));
  assert.equal(event.path, path);
  assert.equal(event.hlc.slice(21), origin);
  observedEvents++;
  const state = projection(event);
  if (!same(state, working)) relations.add("paths-with-event-different-from-working");
  if (same(state, working)) relations.add("paths-with-event-matching-working");
  if (!same(state, heldQueue)) relations.add("paths-with-event-different-from-queue");
 }
 if (events.length) count("paths-with-peer-events");
 for (const relation of relations) count(relation);
 if ((previous !== null && !same(previous, heldQueue)) || relations.has("paths-with-event-different-from-queue")) {
  count("peer-evidence-different-from-queue");
 }
 if ((previous !== null && !same(previous, working)) || relations.has("paths-with-event-different-from-working")) {
  count("peer-evidence-different-from-working");
 }
}
for (const [key,value] of Object.entries(live.summary.counts)) assert.equal(totals[key], value, key);
assert.equal(observedEvents, live.summary.scopedEvents);
console.log(JSON.stringify({scopedPaths:1047,observedEvents,totals}));
